use std::sync::Arc;
use std::collections::BTreeMap;

mod components;
mod models;
#[cfg(windows)]
mod native_menu;
mod paths;
mod resources;
mod utils;
mod ui_language;

use dioxus::prelude::*;
use components::{
    SelectBoard,
    SelectLogicalLayout,
    ButtonCopyLayer,
    ButtonInstall,
    ButtonLoad,
    ButtonSave,
    ButtonTab,
    ErrorMessage,
    FlashDialog,
    Keyboard,
    SelectFnID,
    SelectSingleModKeyID,
    MacroKeySetting,
    MediaKeySetting,
    TrackPointSpeedChart,
    TrackPointSpeedTableEditor,
    TrackPointSpeedPresetButtons,
};




use models::{
    Board, LogicalLayout, GeneralSeitting, MacroKey, 
    default_fn_id, default_macro_key_map, default_media_key_map, MouseButtonSettings,
    default_tp_accel_coeffs, default_single_mod_key_id
};
use utils::load_or_download_firmware;
use ui_language::{UiLanguage, use_ui_language};

// Stylesheets are embedded (not `asset!()`) so the Windows exe runs on its own,
// without an `assets` folder next to it.
const MAIN_CSS: &str = include_str!("../public/styling/main.css");
const TAILWIND_CSS: &str = include_str!("../public/tailwind.css");

// Windows reads its icon from the bundle resource.
#[cfg(target_os = "linux")]
const WINDOW_ICON: &[u8] = include_bytes!("../icons/256x256.png");


fn main() {
    let language = UiLanguage::load(&paths::data_dir());
    let cfg = dioxus::desktop::Config::new().with_window(
        dioxus::desktop::tao::window::WindowBuilder::new()
            .with_title(language.text("window.title")),
    );
    #[cfg(target_os = "linux")]
    let cfg = cfg.with_icon(
        dioxus::desktop::icon_from_memory(WINDOW_ICON).expect("bundled icon must be valid"),
    );
    #[cfg(target_os = "windows")]
    let cfg = {
        let menus = native_menu::NativeMenu::new();
        menus.set_language(language);
        cfg.with_menu(menus.menu.clone()).with_on_window(move |window, dom| {
            use dioxus::desktop::tao::platform::windows::{IconExtWindows, WindowExtWindows};
            use dioxus::desktop::tao::window::Icon;
            window.set_taskbar_icon(Icon::from_resource(32512, None).ok());
            dom.provide_root_context(menus.clone());
        })
    };
    // Keep the WebView2 profile in the data directory rather than next to the
    // exe, so the exe also runs from read-only folders when `data` is absent.
    #[cfg(target_os = "windows")]
    let cfg = cfg.with_data_directory(paths::data_dir().join("webview"));
    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

#[component]
fn App() -> Element {
    let language = use_context_provider(|| Signal::new(UiLanguage::load(&paths::data_dir())));
    let window = dioxus::desktop::use_window();
    #[cfg(windows)]
    let menus = use_context::<native_menu::NativeMenu>();
    use_effect(move || {
        let selected = language();
        window.set_title(selected.text("window.title"));
        #[cfg(windows)]
        menus.set_language(selected);
    });

    let general_setting = GeneralSeitting::load_embedded().expect("bundled settings must be valid");

    // Firmware to be patched
    let exe_url = general_setting.official_firmware_url.clone();
    let firmware_future = use_resource({move || {
        let exe_url_cloned = exe_url.clone();
        async move {
            load_or_download_firmware(&exe_url_cloned).await
        }
    }});

    rsx! {
        style { {MAIN_CSS} }
        style { {TAILWIND_CSS} }
        MainWindow { general_setting, firmware_future }
    }
}

#[cfg(test)]
mod interface_tests {
    use super::*;

    #[component]
    fn InterfacePreview(language: UiLanguage) -> Element {
        use_context_provider(|| Signal::new(language));
        let general_setting = GeneralSeitting::load_embedded().unwrap();
        let firmware_future = use_resource(|| async { Vec::<u8>::new() });
        let flash_job = use_signal(|| None);
        rsx! {
            MainWindow { general_setting, firmware_future }
            FlashDialog { flash_job }
        }
    }

    #[test]
    fn renders_main_window_and_flashing_dialog_in_bundled_languages() {
        for (language, expected) in [
            (UiLanguage::from_code("en"), ["Language / 语言", "Key mapping", "Install firmware", "Make sure that the keyboard is plugged in."]),
            (UiLanguage::from_code("zh-CN"), ["Language / 语言", "键位映射", "安装固件", "请确认键盘已连接。"]),
            (UiLanguage::from_code("zh-TW"), ["Language / 語言", "按鍵對應", "安裝韌體", "請確認鍵盤已連接。"]),
        ] {
            let mut dom = VirtualDom::new_with_props(InterfacePreview, InterfacePreviewProps { language });
            let mutations = format!("{:?}", dom.rebuild_to_vec().edits);
            for label in expected {
                assert!(mutations.contains(label), "Missing {label} for {language:?}");
            }
        }
    }
}

#[component]
pub fn MainWindow(
    general_setting: GeneralSeitting,
    firmware_future: Resource<Vec<u8>>,
) -> Element {

    // General setting 
    let general_setting = Arc::new(general_setting);

    let mut ui_language = use_ui_language();
    let language = ui_language();
    let language_label = language.text("language.selector");

    // Error message
    let mut error_msg: Signal<Option<String>> = use_signal(|| None);

    // Firmware ready to be flashed (shows the install dialog)
    let flash_job: Signal<Option<ku1255_core::flash::CheckedImage>> = use_signal(|| None);

    // Board variables
    let avail_board_cloned = general_setting.avail_boards.clone();
    let selected_board_name = use_signal(|| general_setting.avail_boards.get(0).unwrap().board_name.clone() );
    let selected_board: Memo<Board> = use_memo(move || {
        avail_board_cloned.iter().find(|b| b.board_name == selected_board_name())
            .unwrap_or(avail_board_cloned.get(0).unwrap()).clone()
    });
    
    // Logical layout variables
    let logical_layouts_cloned = general_setting.avail_logical_layouts.clone();
    let selected_logical_layout_name = use_signal(|| { selected_board().default_logical_layout_name });
    let selected_logical_layout: Memo<LogicalLayout>  = use_memo(move || {
        logical_layouts_cloned.iter().find(|l| l.layout_name == selected_logical_layout_name())
            .unwrap_or(logical_layouts_cloned.get(0).unwrap()).clone()
    });

    // ID Layout variables
    let initial_id_cloned = general_setting.initial_id_map.clone();
    // let initial_id_cloned = selected_board().initial_id_map.clone();
    let id_layout_l0 = use_signal(|| initial_id_cloned);
    let id_layout_l1 = use_signal(|| id_layout_l0().clone());

    // Other variables
    let fn_id = use_signal(default_fn_id);
    let single_mod_key_id = use_signal(default_single_mod_key_id);
    let macro_key_map: Signal<BTreeMap<u8, MacroKey>> = use_signal(default_macro_key_map);
    let media_key_map: Signal<BTreeMap<u8, u16>> = use_signal(default_media_key_map);
    let mut mouse_buttons: Signal<MouseButtonSettings> = use_signal(MouseButtonSettings::default);
    let trackpoint_speed_settings: Signal<models::TrackPointSpeedSettings> = use_signal(default_tp_accel_coeffs);

    // UI switch
    let current_tab = use_signal(|| models::Tab::Keyboard);

    rsx! {
        if let Some(msg) = error_msg() {
            ErrorMessage { msg, error_msg }
        }

        if flash_job.read().is_some() {
            FlashDialog { flash_job }
        }

        div { class: "min-h-screen bg-gray-600 text-slate-100",

            div { class: "mx-auto w-full p-4 space-y-4",

                div { class: "flex gap-4 min-h-screen w-full",

                    // Left side bar
                    div { class: "w-min bg-gray-900 p-4 rounded shadow flex flex-col gap-4",
                        div { class: "relative min-w-[9rem]",
                            select {
                                id: "interface-language",
                                class: "w-full cursor-pointer appearance-none rounded border border-white bg-gray-800 px-3 pb-2 pr-8 pt-6 text-sm font-medium text-white hover:bg-gray-700 focus:ring-2 focus:ring-sky-300",
                                value: language.code(),
                                onchange: move |event| {
                                    let selected = UiLanguage::from_code(&event.value());
                                    ui_language.set(selected);
                                    if let Err(error) = selected.save(&paths::data_dir()) {
                                        error_msg.set(Some(format!("Failed to save interface language: {error}")));
                                    }
                                },
                                for available in UiLanguage::available() {
                                    option { key: "{available.code()}", value: available.code(), {available.name()} }
                                }
                            }
                            label { class: "absolute left-3 top-1.5 cursor-pointer text-xs text-gray-300",
                                r#for: "interface-language", {language_label}
                            }
                            span { class: "pointer-events-none absolute bottom-2 right-3 text-gray-200", aria_hidden: "true", "▾" }
                        }
                        hr {}
                        ButtonTab { tabname: language.text("tab.key_mapping").to_owned(), tabkind: models::Tab::Keyboard, current_tab },
                        ButtonTab { tabname: language.text("tab.macros").to_owned(), tabkind: models::Tab::MacroKey, current_tab },
                        ButtonTab { tabname: language.text("tab.media").to_owned(), tabkind: models::Tab::MediaKey, current_tab },
                        ButtonTab { tabname: language.text("tab.trackpoint").to_owned(), tabkind: models::Tab::Trackpoint, current_tab },
                        // ButtonTab { tabname: "⚙ Key matrix", tabkind: models::Tab::KeyMatrix, current_tab }
                        ButtonTab { tabname: language.text("tab.other").to_owned(), tabkind: models::Tab::Others, current_tab }
                        hr {}
                        ButtonLoad {
                            selected_board_name,
                            selected_logical_layout_name,
                            id_layout_l0,
                            id_layout_l1,
                            fn_id,
                            single_mod_key_id,
                            trackpoint_speed_settings,
                            macro_key_map,
                            media_key_map,
                            mouse_buttons,
                        }
                        ButtonSave {
                            selected_board,
                            selected_logical_layout,
                            id_layout_l0,
                            id_layout_l1,
                            fn_id,
                            single_mod_key_id,
                            trackpoint_speed_settings,
                            macro_key_map,
                            media_key_map,
                            mouse_buttons,
                        }
                        ButtonInstall {
                            id_layout_l0,
                            id_layout_l1,
                            firmware_future,
                            fn_id,
                            single_mod_key_id,
                            trackpoint_speed_settings,
                            macro_key_map,
                            media_key_map,
                            mouse_buttons,
                            selected_board,
                            error_msg,
                            flash_job,
                        }
                    }

                    // Wrapper 
                    div { class: "gap-4 space-y-4 w-full min-h-screen",

                        // Board and Language select bar
                        div { class: "w-full bg-gray-900 p-4 rounded shadow flex flex-wrap items-end gap-4",
                            div { class: "flex flex-wrap items-center gap-4",
                                label { class: "text-gray-200", {language.text("layout.keyboard")} }
                                SelectBoard {
                                    general_setting: general_setting.clone(),
                                    selected_board_name,
                                    selected_logical_layout_name,
                                    selected_board,
                                }
                                div { class: "w-4" }
                                label { class: "text-gray-200", {language.text("layout.selector")} }
                                SelectLogicalLayout {
                                    general_setting: general_setting.clone(),
                                    selected_logical_layout_name,
                                    selected_logical_layout,
                                }
                            }
                        }
                        
                        // Main content
                        div { class: "bg-gray-900 rounded flex flex-col p-4 min-h-screen gap-4 overflow-auto",
                            { match current_tab() {
                                    models::Tab::Keyboard => {
                                        rsx! {
                                            Keyboard {
                                                general_setting: general_setting.clone(),
                                                layer_number: 0,
                                                board: selected_board().clone(),
                                                logical_layout: selected_logical_layout().clone(),
                                                id_layout_l0,
                                                id_layout_l1,
                                            }
                                            Keyboard {
                                                general_setting: general_setting.clone(),
                                                layer_number: 1,
                                                board: selected_board().clone(),
                                                logical_layout: selected_logical_layout().clone(),
                                                id_layout_l0,
                                                id_layout_l1,
                                            }
                                            div { class: "flex items-center px-4",
                                                ButtonCopyLayer { id_layout_l0, id_layout_l1 }
                                            }
                                        }                                        
                                    },
                                    models::Tab::MacroKey => {
                                        rsx!{
                                            // div { class: "px-6 overflow-y-auto",
                                                MacroKeySetting {
                                                    general_setting: general_setting.clone(),
                                                    map_key_label: selected_logical_layout().map_key_label.clone(),
                                                    macro_key_map: macro_key_map.clone(),
                                                }
                                            // }
                                        }
                                    },
                                    models::Tab::MediaKey => {
                                        rsx!{
                                            // div { class: "px-6 overflow-y-auto",
                                                MediaKeySetting {
                                                    general_setting: general_setting.clone(),
                                                    media_key_map: media_key_map.clone(),
                                                }
                                            // }
                                        }
                                    },
                                    models::Tab::Trackpoint => {
                                        rsx!{
                                            div { class: "flex gap-12 px-4",
                                                div { class: "flex flex-col space-y-2 min-w-[600px]",
                                                    TrackPointSpeedPresetButtons { 
                                                        tp_data: trackpoint_speed_settings, 
                                                        default_coeffs: default_tp_accel_coeffs().coeffs.clone()
                                                    }
                                                    TrackPointSpeedChart {
                                                        tp_data: trackpoint_speed_settings,
                                                    }
                                                }
                                                div { class: "flex flex-col space-y-2",
                                                    TrackPointSpeedTableEditor {
                                                        tp_data: trackpoint_speed_settings,
                                                    }
                                                    label { class: "text-s text-gray-100 items-right",
                                                        {language.text("trackpoint.driver_hint")}
                                                    }
                                                }
                                            }

                                        }
                                    },
                                    models::Tab::KeyMatrix => {rsx!{}},
                                    models::Tab::Others => {
                                        rsx! {
                                            div { class: "grid grid-cols-[minmax(0,1fr),auto] gap-x-6 gap-y-3 items-center",
                                                label { class: "text-lg", {language.text("other.fn_trigger")} }
                                                SelectFnID {
                                                    general_setting: general_setting.clone(),
                                                    fn_id,
                                                    map_key_label: selected_logical_layout().map_key_label.clone(),
                                                }

                                                label { class: "text-lg", {language.text("other.mod_tap")} }
                                                SelectSingleModKeyID {
                                                    general_setting: general_setting.clone(),
                                                    single_mod_key_id,
                                                    map_key_label: selected_logical_layout().map_key_label.clone(),
                                                }

                                                label { class: "text-lg", {language.text("other.disable_preferred_scrolling")} }
                                                input {
                                                    r#type: "checkbox",
                                                    class: "justify-self-start",
                                                    checked: mouse_buttons().enable_middle_click,
                                                    onchange: move |evt| {
                                                        mouse_buttons.write().enable_middle_click = evt.checked();
                                                    },
                                                }

                                                label { class: "text-lg", {language.text("other.disable_left_click")} }
                                                input {
                                                    r#type: "checkbox",
                                                    class: "justify-self-start",
                                                    checked: mouse_buttons().disable_left_click,
                                                    onchange: move |evt| {
                                                        mouse_buttons.write().disable_left_click = evt.checked();
                                                    },
                                                }

                                                label { class: "text-lg", {language.text("other.disable_right_click")} }
                                                input {
                                                    r#type: "checkbox",
                                                    class: "justify-self-start",
                                                    checked: mouse_buttons().disable_right_click,
                                                    onchange: move |evt| {
                                                        mouse_buttons.write().disable_right_click = evt.checked();
                                                    },
                                                }

                                                label { class: "text-lg", {language.text("other.disable_middle_click")} }
                                                input {
                                                    r#type: "checkbox",
                                                    class: "justify-self-start",
                                                    checked: mouse_buttons().disable_middle_click,
                                                    onchange: move |evt| {
                                                        mouse_buttons.write().disable_middle_click = evt.checked();
                                                    },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
