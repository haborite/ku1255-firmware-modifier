use dioxus::prelude::*;
use crate::ui_language::use_ui_language;
use std::collections::BTreeMap;
use rfd::FileDialog;
use crate::models::{MacroKey, MouseButtonSettings, Board, LogicalLayout, Tab, TrackPointSpeedSettings};
use ku1255_core::flash::CheckedImage;
use crate::paths;
use crate::utils::{
    prepare_firmware,
    load_config,
    save_config,
};

/// Initial folder of the config file dialogs.
fn examples_dir() -> std::path::PathBuf {
    paths::examples_dir().unwrap_or_else(|e| {
        eprintln!("Failed to prepare examples directory: {}", e);
        paths::data_dir()
    })
}

#[component]
pub fn ButtonCopyLayer(
    id_layout_l0: Signal<BTreeMap<u8, Option<u8>>>,
    id_layout_l1: Signal<BTreeMap<u8, Option<u8>>>,    
) -> Element {
    let language = use_ui_language()();
    rsx! {
        div { class: "relative inline-flex",
            button {
                class: "px-4 py-2 bg-gray-500 text-white rounded shadow hover:bg-gray-600",
                onclick: move |_| { id_layout_l1.set(id_layout_l0().clone()) },
                {language.text("mapping.copy_to_second")}
            }
        }
    }
}

#[component]
pub fn ButtonInstall(
    id_layout_l0: Signal<BTreeMap<u8, Option<u8>>>,
    id_layout_l1: Signal<BTreeMap<u8, Option<u8>>>,
    firmware_future: Resource<Vec<u8>>,
    fn_id: Signal<u8>,
    single_mod_key_id: Signal<u8>,
    trackpoint_speed_settings: Signal<TrackPointSpeedSettings>,
    macro_key_map: Signal<BTreeMap<u8, MacroKey>>,
    media_key_map: Signal<BTreeMap<u8, u16>>,
    mouse_buttons: Signal<MouseButtonSettings>,
    selected_board: ReadSignal<Board>,
    error_msg: Signal<Option<String>>,
    flash_job: Signal<Option<CheckedImage>>,
) -> Element {
    let language = use_ui_language()();
    rsx! {
        button {
            class: "px-4 py-2 bg-indigo-900 text-white rounded shadow hover:bg-indigo-600 border border-white",
            onclick: move |_| {
                match prepare_firmware(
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
                ) {
                    Ok(image) => flash_job.set(Some(image)),
                    Err(msg) => error_msg.set(Some(msg)),
                }
            },
            {language.text("flash.title")}
        }
    }
}


#[component]
pub fn ButtonLoad(
    selected_board_name: Signal<String>,
    selected_logical_layout_name: Signal<String>,
    id_layout_l0: Signal<BTreeMap<u8, Option<u8>>>,
    id_layout_l1: Signal<BTreeMap<u8, Option<u8>>>,
    fn_id: Signal<u8>,
    single_mod_key_id: Signal<u8>,
    trackpoint_speed_settings: Signal<TrackPointSpeedSettings>,
    macro_key_map: Signal<BTreeMap<u8, MacroKey>>,
    media_key_map: Signal<BTreeMap<u8, u16>>,
    mouse_buttons: Signal<MouseButtonSettings>,
) -> Element {
    let language = use_ui_language()();
    rsx! {
        button {
            class: "px-4 py-2 bg-gray-800 text-white rounded shadow hover:bg-gray-700 border border-white",
            onclick: move |_| {
                let file = FileDialog::new()
                    .add_filter(language.text("files.config_filter"), &["json"])
                    .set_directory(examples_dir())
                    .set_title(language.text("files.open_title"))
                    .pick_file();
                match file {
                    Some(path) => {
                        match load_config(&path) {
                            Ok(
                                (
                                    loaded_board_name,
                                    loaded_logical_layout_name,
                                    loaded_id_layout_l0,
                                    loaded_id_layout_l1,
                                    loaded_fn_id,
                                    loaded_single_mod_key_id,
                                    loaded_trackpoint_speed_settings,
                                    loaded_macro_key_map,
                                    loaded_media_key_map,
                                    loaded_mouse_buttons,
                                ),
                            ) => {
                                selected_board_name.set(loaded_board_name);
                                selected_logical_layout_name.set(loaded_logical_layout_name);
                                id_layout_l0.set(loaded_id_layout_l0);
                                id_layout_l1.set(loaded_id_layout_l1);
                                fn_id.set(loaded_fn_id);
                                single_mod_key_id.set(loaded_single_mod_key_id);
                                trackpoint_speed_settings.set(loaded_trackpoint_speed_settings);
                                macro_key_map.set(loaded_macro_key_map);
                                media_key_map.set(loaded_media_key_map);
                                mouse_buttons.set(loaded_mouse_buttons);
                            }
                            Err(e) => eprintln!("Failed to load file: {}", e),
                        };
                    }
                    None => println!("file not selected"),
                }
            },
            {language.text("files.load")}
        }
    }
}

#[component]
pub fn ButtonSave(
    selected_board: ReadSignal<Board>,
    selected_logical_layout: Memo<LogicalLayout>,
    id_layout_l0: ReadSignal<BTreeMap<u8, Option<u8>>>,
    id_layout_l1: ReadSignal<BTreeMap<u8, Option<u8>>>,
    fn_id: ReadSignal<u8>,
    single_mod_key_id: ReadSignal<u8>,
    trackpoint_speed_settings: ReadSignal<TrackPointSpeedSettings>,
    macro_key_map: ReadSignal<BTreeMap<u8, MacroKey>>,
    media_key_map: ReadSignal<BTreeMap<u8, u16>>,
    mouse_buttons: ReadSignal<MouseButtonSettings>,
) -> Element {
    let language = use_ui_language()();
    rsx! {
        button {
            class: "px-4 py-2 bg-gray-800 text-white rounded shadow hover:bg-gray-700 border border-white",
            onclick: move |_| {
                let save_path = FileDialog::new()
                    .add_filter(language.text("files.json_filter"), &["json"])
                    .set_directory(examples_dir())
                    .set_file_name("config.json")
                    .set_title(language.text("files.save_title"))
                    .save_file();
                match save_path {
                    Some(path) => {
                        println!("Config file has been saved to: {}", path.display());
                        let _ = save_config(
                            &path,
                            &selected_board().board_name,
                            &selected_logical_layout().layout_name,
                            &id_layout_l0(),
                            &id_layout_l1(),
                            fn_id(),
                            single_mod_key_id(),
                            trackpoint_speed_settings(),
                            &macro_key_map(),
                            &media_key_map(),
                            mouse_buttons(),
                        );
                    }
                    None => println!("Cancel"),
                }
            },
            {language.text("files.save")}
        }
    }
}

#[component]
pub fn ButtonTab(
    tabname: String,
    tabkind: Tab,
    current_tab: Signal<Tab>,
) -> Element {
    let color = if current_tab() == tabkind { "bg-gray-500 hover:bg-gray-500" } else { "bg-gray-900 hover:bg-gray-700" };
    rsx! {
        button {
            class: format!("whitespace-nowrap text-left px-4 py-2 rounded {color}"),
            onclick: move |_| current_tab.set(tabkind),
            {tabname}
        }
    }
}