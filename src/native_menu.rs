use dioxus::desktop::muda::{Menu, PredefinedMenuItem, Submenu};

use crate::ui_language::UiLanguage;

type MenuAction = fn(Option<&str>) -> PredefinedMenuItem;

#[derive(Clone)]
pub struct NativeMenu {
    pub menu: Menu,
    groups: [NativeMenuGroup; 2],
    #[cfg(debug_assertions)]
    debug: (Submenu, [(dioxus::desktop::muda::MenuItem, &'static str); 2]),
}

#[derive(Clone)]
struct NativeMenuGroup {
    submenu: Submenu,
    label: &'static str,
    actions: Vec<(PredefinedMenuItem, &'static str)>,
}

impl NativeMenu {
    pub fn new() -> Self {
        use PredefinedMenuItem as Item;

        // Match the stock Dioxus menu order and use the same native commands.
        let groups = [
            NativeMenuGroup::new(
                "menu.window",
                &[
                    Some((Item::fullscreen, "menu.fullscreen")),
                    None,
                    Some((Item::hide, "menu.hide")),
                    Some((Item::hide_others, "menu.hide_others")),
                    Some((Item::show_all, "menu.show_all")),
                    Some((Item::maximize, "menu.maximize")),
                    Some((Item::minimize, "menu.minimize")),
                    Some((Item::close_window, "menu.close")),
                    None,
                    Some((Item::quit, "menu.quit")),
                ],
            ),
            NativeMenuGroup::new(
                "menu.edit",
                &[
                    Some((Item::undo, "menu.undo")),
                    Some((Item::redo, "menu.redo")),
                    None,
                    Some((Item::cut, "menu.cut")),
                    Some((Item::copy, "menu.copy")),
                    Some((Item::paste, "menu.paste")),
                    None,
                    Some((Item::select_all, "menu.select_all")),
                ],
            ),
        ];
        let menu = Menu::new();
        for group in &groups {
            menu.append(&group.submenu)
                .expect("native menu group should be appendable");
        }
        #[cfg(debug_assertions)]
        let debug = {
            use dioxus::desktop::muda::MenuItem;

            let submenu = Submenu::new(UiLanguage::from_code("en").text("menu.help"), true);
            let items = [
                ("dioxus-toggle-dev-tools", "menu.debug_tools"),
                ("dioxus-float-top", "menu.debug_float"),
            ].map(|(id, label)| {
                let item = MenuItem::with_id(id, UiLanguage::from_code("en").text(label), true, None);
                submenu.append(&item).expect("debug command should be appendable");
                (item, label)
            });
            menu.append(&submenu).expect("debug menu should be appendable");
            (submenu, items)
        };
        Self {
            menu,
            groups,
            #[cfg(debug_assertions)]
            debug,
        }
    }

    pub fn set_language(&self, language: UiLanguage) {
        for group in &self.groups {
            group.submenu.set_text(language.text(group.label));
            for (item, label) in &group.actions {
                item.set_text(language.text(label));
            }
        }
        #[cfg(debug_assertions)]
        {
            self.debug.0.set_text(language.text("menu.help"));
            for (item, label) in &self.debug.1 {
                item.set_text(language.text(label));
            }
        }
    }
}

impl NativeMenuGroup {
    fn new(
        label: &'static str,
        contents: &[Option<(MenuAction, &'static str)>],
    ) -> Self {
        let submenu = Submenu::new(UiLanguage::from_code("en").text(label), true);
        let mut actions = Vec::new();
        for entry in contents {
            if let Some((action, label)) = *entry {
                let item = action(None);
                submenu.append(&item)
                    .expect("native menu command should be appendable");
                actions.push((item, label));
            } else {
                submenu.append(&PredefinedMenuItem::separator())
                    .expect("native menu separator should be appendable");
            }
        }
        Self { submenu, label, actions }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_all_native_menu_labels_without_replacing_commands() {
        let menu = NativeMenu::new();
        let ids = |menu: &NativeMenu| {
            menu.groups.iter()
                .flat_map(|group| group.submenu.items())
                .map(|item| item.id().clone())
                .collect::<Vec<_>>()
        };
        let before = ids(&menu);
        assert_eq!(before.len(), 18);
        assert_eq!(menu.groups[0].actions.len(), 8);
        assert_eq!(menu.groups[1].actions.len(), 6);

        for language in [UiLanguage::from_code("zh-CN"), UiLanguage::from_code("zh-TW"), UiLanguage::from_code("en")] {
            menu.set_language(language);
            assert_eq!(ids(&menu), before);
            for group in &menu.groups {
                assert_eq!(group.submenu.text(), language.text(group.label));
                for (item, label) in &group.actions {
                    assert_eq!(item.text(), language.text(label));
                }
            }
        }
    }
}
