use dioxus::prelude::*;
use std::sync::Arc;
use crate::models::{Board, GeneralSeitting, KeyLabel, LogicalLayout};
use crate::ui_language::use_ui_language;
use std::collections::BTreeMap;

#[component]
pub fn SelectBoard(
    general_setting: Arc<GeneralSeitting>,
    selected_board_name: Signal<String>,
    selected_logical_layout_name: Signal<String>,
    selected_board: Memo<Board>,
) -> Element {
    rsx!{
        select {
            style: format!("width: 250px;"),
            class: "bg-gray-50 border border-gray-300 text-gray-900 text-sm rounded-lg focus:ring-blue-500 focus:border-blue-500 block p-2.5 dark:bg-gray-700 dark:border-gray-600 dark:placeholder-gray-400 dark:text-white dark:focus:ring-blue-500 dark:focus:border-blue-500",
            id: "board-select",
            value: selected_board_name,
            onchange: move |evt| {
                selected_board_name.set(evt.value());
                selected_logical_layout_name.set(selected_board().default_logical_layout_name);
            },
            { general_setting.avail_boards.iter().map(|b|{
                rsx!(option { value: b.board_name.clone(), label: b.board_label.clone() })
            })}
        }
    }
}

#[component]
pub fn SelectLogicalLayout(
    general_setting: Arc<GeneralSeitting>,
    selected_logical_layout_name: Signal<String>,
    selected_logical_layout: Memo<LogicalLayout>,
) -> Element {
    let language = use_ui_language()();
    rsx!{
        select {
            style: format!("width: 250px;"),
            class: "bg-gray-50 border border-gray-300 text-gray-900 text-sm rounded-lg focus:ring-blue-500 focus:border-blue-500 block p-2.5 dark:bg-gray-700 dark:border-gray-600 dark:placeholder-gray-400 dark:text-white dark:focus:ring-blue-500 dark:focus:border-blue-500",
            id: "keyboard-layout-select",
            value: selected_logical_layout_name,
            onmounted: move |_| {
                selected_logical_layout_name.set(selected_logical_layout().layout_name)
            },
            onchange: move |evt| {
                selected_logical_layout_name.set(evt.value());
            },
            { general_setting.avail_logical_layouts.iter().map(|l|{
                let label = match l.layout_name.as_str() {
                    "US_English" => language.text("layout.us"),
                    "UK_English" => language.text("layout.uk"),
                    "JP_Japanese" => language.text("layout.jp"),
                    _ => l.layout_label.as_str(),
                };
                rsx!(option { value: l.layout_name.clone(), label: label.to_owned() })
            })}
        }
    }
}



#[component]
pub fn SelectFnID(
    general_setting: Arc<GeneralSeitting>,
    fn_id: Signal<u8>,
    map_key_label: BTreeMap::<u8, KeyLabel>,
) -> Element {
    let language = use_ui_language()();
    rsx!{
        div { class: "min-w-[6rem]",
            select {
                class: "px-2 py-1 border border-gray-300 rounded text-gray-700 text-sm",
                id: "options",
                value: fn_id(),
                onchange: move |evt| {
                    let new_id: u8 = evt.value().clone().parse().unwrap();
                    fn_id.set(new_id);
                },
                {
                    general_setting.avail_hid_usage_names.iter().map(|(key_id, usage_name)|{
                        let (label, style) = language.key_option(*key_id, map_key_label.get(&*key_id), usage_name);
                        let selected_flag = if *key_id == fn_id() {true} else {false};
                        rsx!(
                            option {
                                class: style,
                                value: *key_id,
                                label: label,
                                selected: selected_flag,
                            }
                        )                                   
                    })
                }
            }
        }
    }
}


#[component]
pub fn SelectSingleModKeyID(
    general_setting: Arc<GeneralSeitting>,
    single_mod_key_id: Signal<u8>,
    map_key_label: BTreeMap::<u8, KeyLabel>,
) -> Element {
    let language = use_ui_language()();
    rsx!{
        div { class: "min-w-[6rem]",
            select {
                class: "px-2 py-1 border border-gray-300 rounded text-gray-700 text-sm",
                id: "options",
                value: single_mod_key_id(),
                onchange: move |evt| {
                    let new_id: u8 = evt.value().clone().parse().unwrap();
                    single_mod_key_id.set(new_id);
                },
                {
                    general_setting.avail_hid_usage_names.iter().map(|(key_id, usage_name)|{
                        let (label, style) = language.key_option(*key_id, map_key_label.get(&*key_id), usage_name);
                        let selected_flag = if *key_id == single_mod_key_id() {true} else {false};
                        rsx!(
                            option {
                                class: style,
                                value: *key_id,
                                label: label,
                                selected: selected_flag,
                            }
                        )                                   
                    })
                }
            }
        }
    }
}
