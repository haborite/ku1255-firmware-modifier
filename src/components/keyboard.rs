use dioxus::prelude::*;
use crate::ui_language::use_ui_language;
use std::sync::Arc;
use std::collections::BTreeMap;
use crate::models::{Board, GeneralSeitting, KeyLabel, LogicalLayout};
use crate::components::Popup;

#[component]
pub fn Keyboard(
    general_setting: Arc<GeneralSeitting>,
    layer_number: u8,
    board: Board,
    logical_layout: LogicalLayout,
    id_layout_l0: Signal<BTreeMap<u8, Option<u8>>>,
    id_layout_l1: Signal<BTreeMap<u8, Option<u8>>>,
) -> Element {
    let language = use_ui_language()();

    let id_layout = { if layer_number == 0 { id_layout_l0 } else { id_layout_l1 } };
    let mut selected_address = use_signal(|| None as Option<u8>);

    rsx! {
        div { class: "p-4 space-y-4",
            div { class: "text-xl font-bold",
                {if layer_number == 0 { language.text("mapping.main_layer") } else { language.text("mapping.second_layer") }}
            }
            div { class: "space-y-1",
                {
                    let al = board.map_address.clone();
                    let wl = board.map_widths.clone();
                    al.into_iter().zip(wl.into_iter()).map(|row| rsx! {
                        div { class: "flex space-x-1",
                            {
                                row.0
                                    .into_iter()
                                    .zip(row.1.into_iter())
                                    .map(|(add_opt, width)| {
                                        let width_str = width.to_string();
                                        let (id_opt, id_opt_org) = match add_opt {
                                            Some(address) => {
                                                (
                                                    id_layout().get(&address).copied(),
                                                    if layer_number == 0 {
                                                        board.initial_id_map.get(&address).copied()
                                                    } else {
                                                        id_layout_l0().get(&address).copied()
                                                    },
                                                )
                                            }
                                            None => (None, None),
                                        };
                                        let key_label = match &id_opt {
                                            Some(Some(kid)) => {
                                                match logical_layout.map_key_label.get(&kid) {
                                                    Some(kl) => kl.clone(),
                                                    None => KeyLabel::new(),
                                                }
                                            }
                                            _ => KeyLabel::new(),
                                        };
                                        let key_title = match id_opt.flatten() {
                                            Some(id) => language.key_face(id, &key_label.default).to_owned(),
                                            None => key_label.default.clone(),
                                        };
                                        let key_default = id_opt.flatten()
                                            .map(|id| language.keycap(id, &key_label.default))
                                            .unwrap_or(&key_label.default).to_owned();
                                        let key_shifted = key_label.shifted.clone();
                                        if let Some(kid) = id_opt {
                                            let border_color = match kid {
                                                None => "border-gray-500",
                                                Some(0..213) => {
                                                    if kid == id_opt_org.unwrap_or(Some(0)) {
                                                        ""
                                                    } else {
                                                        "border-sky-300"
                                                    }
                                                }
                                                Some(213..224) => {
                                                    if kid == id_opt_org.unwrap_or(Some(0)) {
                                                        ""
                                                    } else {
                                                        "border-violet-300"
                                                    }
                                                }
                                                Some(224..231) => {
                                                    if kid == id_opt_org.unwrap_or(Some(0)) {
                                                        ""
                                                    } else {
                                                        "border-sky-300"
                                                    }
                                                }
                                                Some(231) => "border-rose-300",
                                                _ => {
                                                    if kid == id_opt_org.unwrap_or(Some(0)) {
                                                        ""
                                                    } else {
                                                        "border-green-300"
                                                    }
                                                }
                                            };
                                            let text_color = match kid {
                                                None => "text-gray-500",
                                                Some(0..213) => {
                                                    if kid == id_opt_org.unwrap_or(Some(0)) {
                                                        ""
                                                    } else {
                                                        "text-sky-300"
                                                    }
                                                }
                                                Some(213..224) => {
                                                    if kid == id_opt_org.unwrap_or(Some(0)) {
                                                        ""
                                                    } else {
                                                        "text-violet-300"
                                                    }
                                                }
                                                Some(224..231) => {
                                                    if kid == id_opt_org.unwrap_or(Some(0)) {
                                                        ""
                                                    } else {
                                                        "text-sky-300"
                                                    }
                                                }
                                                Some(231) => "text-rose-300",
                                                _ => {
                                                    if kid == id_opt_org.unwrap_or(Some(0)) {
                                                        ""
                                                    } else {
                                                        "text-green-300"
                                                    }
                                                }
                                            };
                                            rsx! {
                                                button {
                                                    title: key_title,
                                                    style: format!("width: {}px; overflow-wrap: anywhere;", width_str),
                                                    class: format!(
                                                        "border {} px-1 py-1 h-10 text-xs flex flex-col items-center justify-center text-center break-words whitespace-normal text-[10px] leading-tight hover:bg-gray-600",
                                                        border_color,
                                                    ),
                                                    onclick: move |_| selected_address.set(add_opt),
                                                    {
                                                        if key_shifted != "" {
                                                            rsx! {
                                                                span { class: format!("text-gray-500 text-[10px]"), "{key_shifted}" }
                                                                span { class: format!("{}", text_color), "{key_default}" }
                                                            }
                                                        } else {
                                                            rsx! {
                                                                span { class: format!("{}", text_color), "{key_default}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            rsx! {
                                                button {
                                                    style: format!("width: {}px;", width_str),
                                                    class: format!("invisible border px-2 py-1 h-10 flex flex-col items-center justify-center"),
                                                }
                                            }
                                        }
                                    })
                            }
                        }
                    })
                }
            }
            Popup {
                general_setting,
                layer_number,
                selected_address,
                id_layout_l0,
                id_layout_l1,
                map_key_label: logical_layout.map_key_label,
            }
        }
    }
}
