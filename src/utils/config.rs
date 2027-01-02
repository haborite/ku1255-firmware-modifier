use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use tempfile::Builder;
use serde_json::{to_writer_pretty, from_reader};
use crate::models::{Config, MacroKey, MouseButtonSettings, TrackPointSpeedSettings};



pub fn load_config(filepath: &Path)
    -> io::Result<(String, String, BTreeMap<u8, Option<u8>>, BTreeMap<u8, Option<u8>>, u8, u8, TrackPointSpeedSettings, BTreeMap<u8, MacroKey>, BTreeMap<u8, u16>, MouseButtonSettings)> 
{
    let file = File::open(filepath)?;
    let config: Config = from_reader(file)?;
    Ok((
        config.physical_layout_name,
        config.logical_layout_name,
        config.layer0,
        config.layer1,
        config.fn_id,
        config.single_mod_key_id,
        config.trackpoint_speed_settings,
        config.macro_key_map,
        config.media_key_map,
        config.mouse_buttons,
    ))
}

pub fn save_config(
    filepath: &Path,
    physical_layout_name: &str,
    logical_layout_name: &str,
    layer0: &BTreeMap<u8, Option<u8>>,
    layer1: &BTreeMap<u8, Option<u8>>,
    fn_id: u8,
    single_mod_key_id: u8,
    trackpoint_speed_settings: TrackPointSpeedSettings,
    macro_key_map: &BTreeMap<u8, MacroKey>,
    media_key_map: &BTreeMap<u8, u16>,
    mouse_buttons: MouseButtonSettings,
) -> io::Result<()> {
    let config = Config {
        config_version: 4,
        physical_layout_name: physical_layout_name.to_string(),
        logical_layout_name: logical_layout_name.to_string(),
        layer0: layer0.clone(),
        layer1: layer1.clone(),
        fn_id,
        single_mod_key_id,
        trackpoint_speed_settings,
        macro_key_map: macro_key_map.clone(),
        media_key_map: media_key_map.clone(),
        mouse_buttons,
    };
    replace_config(filepath, |file| write_config(file, &config))
}

fn write_config(file: impl Write, config: &Config) -> io::Result<()> {
    let mut writer = BufWriter::new(file);
    to_writer_pretty(&mut writer, config)?;
    writer.flush()
}

fn replace_config(
    filepath: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    // Follow the selected link as File::create would, including links to new files.
    let mut target = filepath.to_owned();
    let mut links = 0;
    let permissions = loop {
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.is_symlink() => {
                if links == 40 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput, "Too many symbolic links",
                    ));
                }
                target = target.with_file_name(fs::read_link(&target)?);
                links += 1;
            }
            Ok(meta) if meta.is_file() => {
                // On Unix, rename alone would allow replacing a read-only file.
                File::options().write(true).open(&target)?;
                break Some(meta.permissions());
            }
            Ok(_) => {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "Expected a regular file"));
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => break None,
            Err(err) => return Err(err),
        }
    };
    let parent = target.parent().filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut builder = Builder::new();
    builder.prefix(".ku1255-");
    #[cfg(unix)]
    if permissions.is_none() {
        use std::os::unix::fs::PermissionsExt;
        // For a new config, respect the process umask just as File::create does.
        builder.permissions(fs::Permissions::from_mode(0o666));
    }
    let mut temp = builder.tempfile_in(parent)?;
    write(temp.as_file_mut())?;
    if let Some(permissions) = permissions {
        temp.as_file().set_permissions(permissions)?;
    }
    temp.as_file().sync_all()?;
    temp.persist(target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    const EXAMPLE: &str = include_str!("../../examples/Swap-Fn-Ctrl.json");

    #[test]
    fn saved_config_loads_after_creation_and_overwrite() -> io::Result<()> {
        let dir = tempdir()?;
        let path = dir.path().join("config.json");
        let mut config: Config = serde_json::from_str(EXAMPLE)?;
        for fn_id in [config.fn_id, 0xe3] {
            config.fn_id = fn_id;
            save_config(
                &path, &config.physical_layout_name, &config.logical_layout_name,
                &config.layer0, &config.layer1, config.fn_id, config.single_mod_key_id,
                config.trackpoint_speed_settings.clone(), &config.macro_key_map,
                &config.media_key_map, config.mouse_buttons,
            )?;
            let (_, _, layer0, _, loaded_fn_id, ..) = load_config(&path)?;
            assert_eq!(loaded_fn_id, fn_id);
            assert_eq!(layer0, config.layer0);
        }
        Ok(())
    }

    #[test]
    fn flush_failure_reports_error_and_keeps_original_file() -> io::Result<()> {
        struct FailOnFlush<'a>(&'a mut File);

        impl Write for FailOnFlush<'_> {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.0.write(buf)
            }

            fn flush(&mut self) -> io::Result<()> {
                Err(io::Error::other("injected flush failure"))
            }
        }

        let dir = tempdir()?;
        let path = dir.path().join("config.json");
        fs::write(&path, EXAMPLE)?;
        let mut config: Config = serde_json::from_str(EXAMPLE)?;
        config.layer0.clear();
        let err = replace_config(&path, |file| write_config(FailOnFlush(file), &config))
            .unwrap_err();
        assert_eq!(err.to_string(), "injected flush failure");
        assert_eq!(fs::read_to_string(&path)?, EXAMPLE);
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn replacing_through_a_symlink_preserves_link_and_target_permissions() -> io::Result<()> {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let dir = tempdir()?;
        let target = dir.path().join("target.json");
        let link = dir.path().join("config.json");
        symlink("target.json", &link)?;
        replace_config(&link, |file| file.write_all(b"old"))?;
        fs::set_permissions(&target, fs::Permissions::from_mode(0o640))?;
        replace_config(&link, |file| file.write_all(b"new"))?;
        assert!(link.is_symlink());
        assert_eq!(fs::read_to_string(&target)?, "new");
        assert_eq!(fs::metadata(target)?.permissions().mode() & 0o777, 0o640);
        Ok(())
    }
}
