# Interface translations

Use **Language / 语言** at the top of the sidebar to change the application interface language. The **Keyboard layout** selector controls the keyboard layout and key legends.

## Add a language

Create one UTF-8 JSON file named after its language code. To try a language without rebuilding, put the file in the `locales/` subdirectory of the app data directory and restart the app. In the Windows portable zip, this directory is `data/locales/` next to the executable. To bundle the language with the app, add the same file to this repository's `locales/` directory.

For example, `ja.json` with the following contents adds Japanese to the language selector and translates one sidebar item. Missing entries use English.

```json
{
  "code": "ja",
  "name": "日本語",
  "messages": {
    "tab.key_mapping": "⌨ キー割り当て"
  }
}
```

Use [en.json](en.json) for the interface strings and [zh-CN.json](zh-CN.json) or [zh-TW.json](zh-TW.json) for a complete example with HID labels. The optional sections can all live in the same file.

| Section | What to translate |
| --- | --- |
| `messages` | Interface, native menu, dialog, and flashing text. Keep the message IDs and placeholders such as `{address}` and `{detail}`. |
| `keyboard_keys`, `media_keys` | Display labels keyed by hexadecimal HID usage IDs. Keep the IDs as written. |
| `keycaps` | Optional compact keyboard labels by hexadecimal ID. The selector and tooltip keep the full label. Layout characters take precedence. |
| `diagnostics`, `diagnostic_prefixes` | Messages and prefixes passed through by the app. Keep the English lookup keys as written. |

To customize a bundled locale locally, place a JSON file with the same code in the app data directory's `locales/` subdirectory. The file overrides the entries it provides. The app keeps bundled entries and English fallbacks for the remaining strings.
