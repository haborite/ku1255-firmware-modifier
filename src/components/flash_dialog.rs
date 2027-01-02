use dioxus::prelude::*;
use crate::ui_language::use_ui_language;
use futures_util::StreamExt;
use ku1255_core::flash::{self, CheckedImage, Event};
use crate::utils::{custom_diff_path, HidTransport};

#[derive(Clone, PartialEq)]
enum FlashState {
    Ready,
    Running,
    Succeeded,
    Failed(String),
}

enum Update {
    Event(Event),
    Done(Result<(), String>),
}

#[component]
pub fn FlashDialog(flash_job: Signal<Option<CheckedImage>>) -> Element {
    let language = use_ui_language()();
    let mut state = use_signal(|| FlashState::Ready);
    let mut log: Signal<Vec<String>> = use_signal(|| {
        let mut lines = vec!["✓ Firmware safety check PASSED.".to_string()];
        if let Some(path) = custom_diff_path() {
            lines.push(format!("⚠ Built with the CUSTOM template {}.", path.display()));
            lines.push("  Remove it to use the bundled template again.".to_string());
        }
        lines.push("Make sure that the keyboard is plugged in, then press Start.".to_string());
        lines
    });
    let mut progress = use_signal(|| (0usize, 1usize));

    let start = move |_| {
        let Some(image) = flash_job() else { return };
        state.set(FlashState::Running);
        log.set(Vec::new());
        progress.set((0, 1));

        let (tx, mut rx) = futures_channel::mpsc::unbounded::<Update>();
        std::thread::spawn(move || {
            let result = HidTransport::open().and_then(|mut transport| {
                flash::flash(&mut transport, &image, &mut |event| {
                    let _ = tx.unbounded_send(Update::Event(event));
                })
            });
            let _ = tx.unbounded_send(Update::Done(result));
        });
        spawn(async move {
            while let Some(update) = rx.next().await {
                match update {
                    Update::Event(Event::Message(msg)) => log.write().push(msg),
                    Update::Event(Event::Progress { sent, last }) => progress.set((sent, last.max(1))),
                    Update::Done(Ok(())) => {
                        progress.set((1, 1));
                        state.set(FlashState::Succeeded);
                    }
                    Update::Done(Err(msg)) => {
                        log.write().push(format!("Error: {msg}"));
                        state.set(FlashState::Failed(msg));
                    }
                }
            }
        });
    };

    let (sent, last) = progress();
    let percent = sent * 100 / last;
    let (banner_class, banner) = match state() {
        FlashState::Ready => ("text-slate-100", language.text("flash.ready")),
        FlashState::Running => ("text-yellow-300", language.text("flash.running")),
        FlashState::Succeeded => (
            "text-green-400",
            language.text("flash.finished"),
        ),
        FlashState::Failed(_) => (
            "text-red-400",
            language.text("flash.failed"),
        ),
    };
    let running = state() == FlashState::Running;
    let start_label = if matches!(state(), FlashState::Failed(_)) {
        language.text("common.retry")
    } else {
        language.text("common.start")
    };
    let close_label = if matches!(state(), FlashState::Succeeded) {
        language.text("common.finish")
    } else {
        language.text("common.cancel")
    };

    rsx! {
        div { class: "fixed inset-0 flex items-center justify-center bg-black bg-opacity-50 z-50",
            div { class: "bg-gray-900 text-slate-100 p-6 rounded-xl shadow-lg w-[36rem] max-w-full flex flex-col gap-3",
                strong { class: "text-lg", {language.text("flash.title")} }
                p { class: "font-bold {banner_class}", "{banner}" }
                div { class: "w-full h-3 bg-gray-700 rounded",
                    div { class: "h-3 bg-indigo-500 rounded", style: "width: {percent}%" }
                }
                pre { class: "bg-black text-xs p-2 h-48 overflow-y-auto whitespace-pre-wrap break-words rounded",
                    { log.read().iter().map(|line| language.diagnostic(line)).collect::<Vec<_>>().join("\n") }
                }
                div { class: "flex justify-end gap-2",
                    if !matches!(state(), FlashState::Succeeded) {
                        button {
                            class: "px-4 py-2 bg-indigo-900 text-white rounded shadow hover:bg-indigo-600 border border-white disabled:opacity-50",
                            disabled: running,
                            onclick: start,
                            { start_label }
                        }
                    }
                    button {
                        class: "px-4 py-2 bg-gray-800 text-white rounded shadow hover:bg-gray-700 border border-white disabled:opacity-50",
                        disabled: running,
                        onclick: move |_| flash_job.set(None),
                        { close_label }
                    }
                }
            }
        }
    }
}
