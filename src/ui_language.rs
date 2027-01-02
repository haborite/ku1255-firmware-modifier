use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::OnceLock;

use dioxus::prelude::{Signal, use_context};
use include_dir::{Dir, include_dir};
use serde::{Deserialize, Deserializer};

use crate::models::KeyLabel;

const PREFERENCE_FILE: &str = "interface-language.txt";
static BUNDLED_LOCALES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/locales");
static CATALOG: OnceLock<LanguageCatalog> = OnceLock::new();

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Locale {
    code: String,
    name: String,
    #[serde(default)]
    messages: BTreeMap<String, String>,
    #[serde(default, deserialize_with = "hid_labels")]
    keyboard_keys: BTreeMap<u16, String>,
    #[serde(default, deserialize_with = "hid_labels")]
    media_keys: BTreeMap<u16, String>,
    #[serde(default, deserialize_with = "hid_labels")]
    keycaps: BTreeMap<u16, String>,
    #[serde(default)]
    diagnostics: BTreeMap<String, String>,
    #[serde(default)]
    diagnostic_prefixes: BTreeMap<String, String>,
}

fn hid_labels<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BTreeMap<u16, String>, D::Error> {
    use serde::de::Error;

    let mut labels = BTreeMap::new();
    for (hex, label) in BTreeMap::<String, String>::deserialize(deserializer)? {
        let id = u16::from_str_radix(&hex, 16)
            .map_err(|_| D::Error::custom(format!("invalid hexadecimal HID ID {hex}")))?;
        if labels.insert(id, label).is_some() {
            return Err(D::Error::custom(format!("duplicate HID ID {hex}")));
        }
    }
    Ok(labels)
}

impl Locale {
    fn parse(text: &str) -> Result<Self, String> {
        let mut locale: Self = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|error| error.to_string())?;
        if locale.name.trim().is_empty()
            || !locale.code.split('-').all(|part| {
                !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
            })
        {
            return Err("language code or display name is invalid".into());
        }
        locale.messages.retain(|_, value| !value.trim().is_empty());
        locale.keyboard_keys.retain(|_, value| !value.trim().is_empty());
        locale.keycaps.retain(|_, value| !value.trim().is_empty());
        locale.media_keys.retain(|_, value| !value.trim().is_empty());
        locale.diagnostics.retain(|_, value| !value.trim().is_empty());
        locale.diagnostic_prefixes.retain(|key, value| !key.is_empty() && !value.trim().is_empty());
        Ok(locale)
    }

    fn apply_override(&mut self, user: Locale) {
        self.name = user.name;
        self.messages.extend(user.messages);
        self.keyboard_keys.extend(user.keyboard_keys);
        self.keycaps.extend(user.keycaps);
        self.media_keys.extend(user.media_keys);
        self.diagnostics.extend(user.diagnostics);
        self.diagnostic_prefixes.extend(user.diagnostic_prefixes);
    }
}

struct LanguageCatalog {
    locales: BTreeMap<String, Locale>,
}

impl LanguageCatalog {
    fn load(dir: &Path) -> Self {
        let mut locales = BTreeMap::new();
        for file in BUNDLED_LOCALES.files() {
            if file.path().extension().and_then(|name| name.to_str()) != Some("json") {
                continue;
            }
            let text = file.contents_utf8().expect("bundled language files must be UTF-8");
            let locale = Locale::parse(text).expect("invalid bundled language file");
            assert_eq!(
                file.path().file_stem().and_then(|name| name.to_str()),
                Some(locale.code.as_str()),
                "bundled language filename must match its code"
            );
            locales.insert(locale.code.clone(), locale);
        }
        assert!(locales.contains_key("en"), "the English fallback must be bundled");

        if let Ok(entries) = fs::read_dir(dir.join("locales")) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|extension| extension.to_str()) != Some("json")
                    || !entry.file_type().is_ok_and(|kind| kind.is_file())
                {
                    continue;
                }
                let parsed = fs::read_to_string(&path)
                    .map_err(|error| error.to_string())
                    .and_then(|text| Locale::parse(&text));
                match parsed {
                    Ok(locale) if path.file_stem().and_then(|stem| stem.to_str()) == Some(locale.code.as_str()) => {
                        if let Some(existing) = locales.get_mut(&locale.code) {
                            existing.apply_override(locale);
                        } else {
                            locales.insert(locale.code.clone(), locale);
                        }
                    }
                    Ok(_) => eprintln!("Ignoring {}: file name must match its language code", path.display()),
                    Err(error) => eprintln!("Ignoring {}: {error}", path.display()),
                }
            }
        }
        Self { locales }
    }

    fn select(&self, code: &str) -> LanguageSelection<'_> {
        let english = &self.locales["en"];
        LanguageSelection {
            locale: self.locales.get(code.trim()).unwrap_or(english),
            english,
        }
    }

    fn preference(&self, dir: &Path) -> LanguageSelection<'_> {
        let code = fs::read_to_string(dir.join(PREFERENCE_FILE)).unwrap_or_default();
        self.select(&code)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LanguageSelection<'a> {
    locale: &'a Locale,
    english: &'a Locale,
}

impl PartialEq for LanguageSelection<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.locale, other.locale) && std::ptr::eq(self.english, other.english)
    }
}

pub type UiLanguage = LanguageSelection<'static>;

fn catalog() -> &'static LanguageCatalog {
    CATALOG.get_or_init(|| LanguageCatalog::load(&crate::paths::data_dir()))
}

impl UiLanguage {
    pub fn from_code(code: &str) -> Self {
        catalog().select(code)
    }

    pub fn available() -> impl Iterator<Item = Self> {
        let catalog = catalog();
        catalog.locales.keys().map(|code| catalog.select(code))
    }

    pub fn load(dir: &Path) -> Self {
        catalog().preference(dir)
    }
}

impl<'a> LanguageSelection<'a> {
    pub fn code(self) -> &'a str {
        &self.locale.code
    }

    pub fn name(self) -> &'a str {
        &self.locale.name
    }

    pub fn text(self, key: &'static str) -> &'a str {
        self.locale.messages.get(key)
            .or_else(|| self.english.messages.get(key))
            .map(String::as_str)
            .unwrap_or(key)
    }

    pub fn format(self, key: &'static str, values: &[(&str, &str)]) -> String {
        let mut output = String::new();
        for segment in self.text(key).split_inclusive('}') {
            if let Some((before, parameter)) = segment.strip_suffix('}').and_then(|part| part.rsplit_once('{'))
                && let Some((_, value)) = values.iter().find(|(name, _)| *name == parameter)
            {
                output.push_str(before);
                output.push_str(value);
            } else {
                output.push_str(segment);
            }
        }
        output
    }

    pub fn save(self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let temporary = dir.join(format!("{PREFERENCE_FILE}.{}.tmp", std::process::id()));
        fs::write(&temporary, self.code())?;
        let result = fs::rename(&temporary, dir.join(PREFERENCE_FILE));
        if result.is_err() {
            let _ = fs::remove_file(temporary);
        }
        result
    }

    pub fn media_label<'b>(self, id: u16, original: &'b str) -> &'b str where 'a: 'b {
        self.locale.media_keys.get(&id)
            .or_else(|| self.english.media_keys.get(&id))
            .map(String::as_str).unwrap_or(original)
    }

    fn keyboard_label<'b>(self, id: u8, original: &'b str) -> &'b str where 'a: 'b {
        self.locale.keyboard_keys.get(&u16::from(id))
            .or_else(|| self.english.keyboard_keys.get(&u16::from(id)))
            .map(String::as_str).unwrap_or(original)
    }

    pub fn keycap<'b>(self, id: u8, original: &'b str) -> &'b str where 'a: 'b {
        if Self::use_layout_label(id, original) {
            return original;
        }
        self.locale.keycaps.get(&u16::from(id)).map(String::as_str)
            .unwrap_or_else(|| self.keyboard_label(id, original))
    }

    fn use_layout_label(id: u8, original: &str) -> bool {
        original.is_empty() || !original.is_ascii() || matches!(id, 0x04..=0x27 | 0x2d..=0x38)
    }

    pub fn key_face<'b>(self, id: u8, original: &'b str) -> &'b str where 'a: 'b {
        if Self::use_layout_label(id, original) {
            return original;
        }
        self.keyboard_label(id, original)
    }

    pub fn key_option(
        self, id: u8, key: Option<&KeyLabel>, usage_name: &str,
    ) -> (String, &'static str) {
        if let Some(key) = key.filter(|key| !key.default.is_empty()) {
            let base = self.key_face(id, &key.default);
            let label = if key.shifted.is_empty() {
                base.to_owned()
            } else {
                format!("{base}{}{shifted}", self.text("key.shift_separator"), shifted = key.shifted)
            };
            (label, "text-gray-700")
        } else {
            let label = self.keyboard_label(id, usage_name);
            (format!("{{ {id:02X}: {label} }}"), "text-gray-400")
        }
    }

    pub fn diagnostic<'b>(self, message: &'b str) -> Cow<'b, str> where 'a: 'b {
        if let Some(translation) = self.locale.diagnostics.get(message)
            .or_else(|| self.english.diagnostics.get(message))
        {
            return Cow::Borrowed(translation);
        }
        if let Some(cause) = message.strip_prefix("Error: ") {
            return Cow::Owned(self.format("diagnostic.error", &[("detail", &self.diagnostic(cause))]));
        }
        if let Some(count) = message.strip_suffix(" device(s) found. Connect exactly one keyboard.") {
            return Cow::Owned(self.format("diagnostic.device_count", &[("count", count)]));
        }
        if let Some(path) = message.strip_prefix("⚠ Built with the CUSTOM template ") {
            return Cow::Owned(self.format("diagnostic.custom_template", &[("path", path)]));
        }
        for (prefix, key) in [("Erasing ", "diagnostic.erase"), ("Programming from ", "diagnostic.program")] {
            if let Some((start, end)) = message
                .strip_prefix(prefix)
                .and_then(|range| range.strip_suffix("..."))
                .and_then(|range| range.split_once(" to "))
            {
                return Cow::Owned(self.format(key, &[("start", start), ("end", end)]));
            }
        }
        let prefix = self.locale.diagnostic_prefixes.keys().chain(self.english.diagnostic_prefixes.keys())
            .filter(|prefix| message.starts_with(prefix.as_str()))
            .max_by_key(|prefix| prefix.len());
        if let Some(prefix) = prefix {
            let translation = self.locale.diagnostic_prefixes.get(prefix)
                .or_else(|| self.english.diagnostic_prefixes.get(prefix)).unwrap();
            return Cow::Owned(format!("{translation}{}", self.diagnostic(&message[prefix.len()..])));
        }
        Cow::Borrowed(message)
    }
}

pub fn use_ui_language() -> Signal<UiLanguage> {
    use_context()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chinese_file_covers_all_hid_ids_and_english_message_keys() {
        use crate::models::GeneralSeitting;

        let bundled = GeneralSeitting::load_embedded().unwrap();
        for source in [include_str!("../locales/zh-CN.json"), include_str!("../locales/zh-TW.json")] {
            let zh = Locale::parse(source).unwrap();
            let en = Locale::parse(include_str!("../locales/en.json")).unwrap();
            assert_eq!(en.messages.keys().collect::<Vec<_>>(), zh.messages.keys().collect::<Vec<_>>());
            assert_eq!(bundled.avail_media_key_usage_names.keys().copied().collect::<Vec<_>>(),
                       zh.media_keys.keys().copied().collect::<Vec<_>>());
            assert_eq!(bundled.avail_hid_usage_names.keys().map(|id| u16::from(*id)).collect::<Vec<_>>(),
                       zh.keyboard_keys.keys().copied().collect::<Vec<_>>());
            assert_eq!(zh.media_keys.len(), 449);
            assert_eq!(zh.keyboard_keys.len(), 256);
            assert!(zh.keycaps.keys().all(|id| zh.keyboard_keys.contains_key(id)));
        }
    }

    #[test]
    fn short_keycaps_keep_full_option_names() {
        let mut key = KeyLabel::new();
        key.default = "PrtSc".into();
        for (code, short) in [("zh-CN", "截屏"), ("zh-TW", "截圖")] {
            let lang = UiLanguage::from_code(code);
            assert_eq!(lang.keycap(0x46, "PrtSc"), short);
            assert_eq!(lang.key_option(0x46, Some(&key), "").0, format!("{short}（Print Screen）"));
            assert_eq!(lang.keycap(0x46, "かな"), "かな");
        }
    }

    #[test]
    fn localizes_brightness_and_keeps_layout_characters() {
        let zh = UiLanguage::from_code("zh-CN");
        let en = UiLanguage::from_code("en");
        assert_eq!(zh.media_label(0x71, "Display Brightness"), "显示器亮度");
        assert_eq!(zh.media_label(0x67, "Picture-in-Picture Toggle"), "切换画中画");
        assert_eq!(en.media_label(0x71, "Display Brightness"), "Display Brightness");
        assert_eq!(zh.key_face(0xce, "Brightness --"), "降低亮度");
        assert_eq!(zh.key_face(0xcf, "Brightness ++"), "提高亮度");
        assert_eq!(en.key_face(0xcf, "Brightness ++"), "Brightness ++");
        assert_eq!(zh.key_option(0xc6, None, "Keypad >").0, "{ C6: 小键盘 > }");
        assert_eq!(zh.key_face(0x88, "カナ/ひら"), "カナ/ひら");
        let mut letter = KeyLabel::new();
        letter.default = "a".into();
        letter.shifted = "A".into();
        assert_eq!(zh.key_option(4, Some(&letter), "a and A").0, "a / A");
        assert_eq!(en.key_option(4, Some(&letter), "a and A").0, "a and A");
    }

    #[test]
    fn discovers_one_new_language_file_and_falls_back_to_english() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("ku1255-ui-catalog-{}", std::process::id()));
        fs::create_dir(&dir)?;
        fs::create_dir(dir.join("locales"))?;
        let result = (|| {
            fs::write(dir.join("locales/x-test.json"), r#"{
                "code":"x-test", "name":"日本語",
                "messages":{"flash.title":"ファームウェアのインストール","files.save":""},
                "media_keys":{"71":"画面の明るさ"},
                "keyboard_keys":{"CE":"輝度を下げる"},
                "diagnostics":{"Success!":"完了しました！"}
            }"#)?;
            fs::write(dir.join("locales/xx.json"), "{ not valid")?;
            fs::write(dir.join("locales/zh-CN.json"), r#"{
                "code":"zh-CN","name":"简体中文","messages":{"files.save":"存储配置"}
            }"#)?;
            let catalog = LanguageCatalog::load(&dir);
            assert!(catalog.locales.contains_key("en"));
            assert!(catalog.locales.contains_key("zh-CN"));
            assert!(!catalog.locales.contains_key("xx"));
            assert_eq!(catalog.preference(&dir).code(), "en");
            let ja = catalog.select("x-test");
            assert_eq!(ja.name(), "日本語");
            assert_eq!(ja.text("flash.title"), "ファームウェアのインストール");
            assert_eq!(ja.text("files.save"), "Save config");
            assert_eq!(ja.text("menu.window"), "Window");
            assert_eq!(ja.media_label(0x71, "Display Brightness"), "画面の明るさ");
            assert_eq!(ja.media_label(0x70, "Display Brightness Decrement"), "Display Brightness Decrement");
            assert_eq!(ja.key_face(0xce, "Brightness --"), "輝度を下げる");
            assert_eq!(ja.diagnostic("Success!"), "完了しました！");
            assert_eq!(catalog.select("zh-CN").text("files.save"), "存储配置");
            assert_eq!(catalog.select("zh-CN").text("flash.title"), "安装固件");
            ja.save(&dir)?;
            assert_eq!(LanguageCatalog::load(&dir).preference(&dir).code(), "x-test");
            catalog.select("zh-CN").save(&dir)?;
            assert_eq!(catalog.preference(&dir).code(), "zh-CN");
            fs::write(dir.join(PREFERENCE_FILE), "unknown")?;
            assert_eq!(catalog.preference(&dir).code(), "en");
            Ok(())
        })();
        for name in ["x-test.json", "xx.json", "zh-CN.json"] {
            let _ = fs::remove_file(dir.join("locales").join(name));
        }
        let _ = fs::remove_file(dir.join(PREFERENCE_FILE));
        fs::remove_dir(dir.join("locales"))?;
        fs::remove_dir(dir)?;
        result
    }

    #[test]
    fn flashing_diagnostics_keep_original_details() {
        let error = "Error: Failed to open the keyboard: example OS error";
        let en = UiLanguage::from_code("en");
        let zh = UiLanguage::from_code("zh-CN");
        assert_eq!(en.diagnostic(error), error);
        assert_eq!(zh.diagnostic(error), "错误：无法打开键盘：example OS error");
        assert_eq!(zh.diagnostic("0 device(s) found. Connect exactly one keyboard."),
                   "检测到 0 个设备。请只连接一把键盘。");
        assert_eq!(zh.diagnostic("Programming from 0x0010 to 0x0100..."),
                   "正在写入 0x0010 至 0x0100 区域……");
        assert_eq!(zh.format("diagnostic.custom_template", &[("path", "x{path}.json")]),
                   "⚠ 固件使用自定义模板生成：x{path}.json");
    }
}
