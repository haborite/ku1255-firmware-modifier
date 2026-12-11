//! Checks the Rust sn8 tools against outputs of the original Python tools.
//!
//! The Lenovo installer cannot be redistributed, so these tests need its path
//! in `KU1255_INSTALLER`; they are skipped (pass) when it is not set.
//! Expected hashes were produced with dissn8.py / assn8.py.

use std::collections::HashMap;
use std::path::Path;

use ku1255_core::{diff, format, installer, sn8, template};
use sha2::{Digest, Sha256};

const INSTALLER_SHA256: &str = "7116a3819ee094857d21e4671cb6cf953d582372126f0f6728f6b2421eda7bd4";
const FW_ORG_SHA256: &str = "286c7ea1a524456c0069ec9f3ebe7d4646665e07ed300f18b229f5cdbf6c9c55";
/// dissn8.py -c sn8f2288.cfg fw_org.bin
const FW_ORG_ASM_SHA256: &str = "a9e06df52b36800ff61a81ce45f4489cf6cb495be9dea4a7e632bc1c786e18bd";
/// assn8.py on the template rendered with default values
const FW_DEFAULT_BIN_SHA256: &str =
    "566541dad80550342169c108bef1b44bce34bea09a8d5fb3cd162cb77ad71b6a";

fn sha256(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn original_firmware() -> Option<Vec<u8>> {
    let Ok(path) = std::env::var("KU1255_INSTALLER") else {
        eprintln!("KU1255_INSTALLER not set; skipping");
        return None;
    };
    let installer = std::fs::read(path).expect("read installer");
    assert_eq!(sha256(&installer), INSTALLER_SHA256);
    let fw = installer::extract_fw_from_installer_to_vec(&installer).unwrap();
    assert_eq!(sha256(&fw), FW_ORG_SHA256);
    Some(fw)
}

#[test]
fn disassembly_matches_python() {
    let Some(fw) = original_firmware() else {
        return;
    };
    let asm = sn8::disassemble(&fw, &sn8::Chip::sn8f2288()).unwrap();
    assert_eq!(sha256(asm.as_bytes()), FW_ORG_ASM_SHA256);
}

#[test]
fn disassembly_reassembles_to_original() {
    let Some(fw) = original_firmware() else {
        return;
    };
    let asm = sn8::disassemble(&fw, &sn8::Chip::sn8f2288()).unwrap();
    let bin = sn8::assemble(&asm).unwrap();
    assert_eq!(sha256(&bin), FW_ORG_SHA256);
}

#[test]
fn default_template_assembles_like_python() {
    let Some(fw) = original_firmware() else {
        return;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();

    let org_asm = sn8::disassemble(&fw, &sn8::Chip::sn8f2288()).unwrap();
    let fmt_asm = format::format_asm(&org_asm);
    let tmp_asm =
        diff::apply_diff(&fmt_asm, &read("template/diff.json"), &read("template/comments.txt")).unwrap();
    let mod_asm = template::render_template(&tmp_asm, &HashMap::new(), &HashMap::new()).unwrap();

    let bin = sn8::assemble(&mod_asm).unwrap();
    assert_eq!(sha256(&bin), FW_DEFAULT_BIN_SHA256);
}

#[test]
fn disabling_mouse_buttons_changes_only_their_instructions() {
    let Some(fw) = original_firmware() else {
        return;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();

    let org_asm = sn8::disassemble(&fw, &sn8::Chip::sn8f2288()).unwrap();
    let fmt_asm = format::format_asm(&org_asm);
    let tmp_asm =
        diff::apply_diff(&fmt_asm, &read("template/diff.json"), &read("template/comments.txt")).unwrap();
    let render = |choices: &[(&str, usize)]| {
        let e: HashMap<String, usize> = choices.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        let asm = template::render_template(&tmp_asm, &HashMap::new(), &e).unwrap();
        (sn8::assemble(&asm).unwrap(), asm)
    };
    let (default_bin, default_asm) = render(&[]);
    let (bin, asm) =
        render(&[("lclick_disable", 1), ("rclick_disable", 1), ("mclick_disable", 1)]);

    // Same-size replacements only, so no address shifts:
    // 3 button-set instructions + 2 middle-button masks of the preferred-scrolling path.
    let changed = (0..bin.len() / 2)
        .filter(|i| bin[2 * i..2 * i + 2] != default_bin[2 * i..2 * i + 2])
        .count();
    assert_eq!(changed, 5);

    let count = |asm: &str, ins: &[&str]| {
        asm.lines()
            .map(|l| l.split(';').next().unwrap().split_whitespace().collect::<Vec<_>>())
            .filter(|w| w == ins)
            .count()
    };
    // `BSET 0x2c.N` (set mouse_buttons.N) becomes `BCLR 0x2c.N`.
    for bit in ["0x2c.0", "0x2c.1", "0x2c.2"] {
        assert_eq!(count(&default_asm, &["BSET", bit]), 1);
        assert_eq!(count(&asm, &["BSET", bit]), 0);
        assert_eq!(count(&asm, &["BCLR", bit]), count(&default_asm, &["BCLR", bit]) + 1);
    }
    // tp_mouse_buttons.2 is masked out when ThinkPad preferred scrolling is active.
    let and04 = ["AND", "A,", "#0x04"];
    assert_eq!(count(&asm, &and04), count(&default_asm, &and04) - 2);
}
