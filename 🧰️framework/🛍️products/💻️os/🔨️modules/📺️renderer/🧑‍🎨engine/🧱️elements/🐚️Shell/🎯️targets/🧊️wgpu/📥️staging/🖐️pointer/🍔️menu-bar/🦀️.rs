//! 🍔️ Opening, stepping and activating the in-window menu bar in the shared context menu.

use super::*;

const SHELL_MENU_ROW_PREFIX: &str = "shell.menu-row.";

fn menu_bar_rows(menu: ShellMenuBarMenu) -> Vec<ContextMenuItem> {
    let id = menu.id;
    let mut rows = Vec::new();
    for (section, entries) in menu.sections.into_iter().enumerate() {
        if section > 0 {
            rows.push(ContextMenuItem { id: format!("{SHELL_MENU_ROW_PREFIX}{id}.separator.{section}"), separator: true, ..Default::default() });
        }
        for entry in entries {
            let action = entry.item.dispatch_action.or_else(|| entry.item.action.map(|action| ActionDescriptor { controller_id: SHELL_MENU_CONTROLLER_ID.into(), action, args: None }));
            rows.push(ContextMenuItem { id: format!("{SHELL_MENU_ROW_PREFIX}{id}.{}", entry.item.id), label: entry.item.label, shortcut: entry.shortcut, action, ..Default::default() });
        }
    }
    rows
}

/// 🏷️ The menu a navbar control opens: a menu id, or `compact`; `None` for every other control.
pub fn menu_bar_control(control_id: &str) -> Option<&str> {
    control_id.strip_prefix(SHELL_MENU_CONTROL_PREFIX)
}

impl<'ctx> PointerCtx<'ctx> {
    /// 🧭️ Pointer and keyboard activation use the window captured when the menu opened.
    pub async fn activate_menu_descriptor(&mut self, descriptor: ActionDescriptor) -> Result<(), String> {
        if descriptor.controller_id == SHELL_MENU_CONTROLLER_ID {
            if descriptor.action == semio_framework::FOCUS_WINDOW_ACTION_ID {
                let (action, owner) = self.docs.window_focus_activation(&descriptor, self.plugins).ok_or("window focus owner retired")?;
                return self.as_actions().dispatch_action_for_owner(action, Some(owner)).await;
            }
            return self.activate_palette_action(&descriptor.action).await;
        }
        match descriptor.action.as_str() {
            "shell.openPalette" => self.commands.set_search_open(true, self.input),
            "shell.openActionPane" => {
                let Some(args) = descriptor.args.as_ref() else { return Ok(()) };
                let Some(id) = args.get("windowId").and_then(|value| value.as_str()) else { return Ok(()) };
                let Some(action) = args.get("actionId").and_then(|value| value.as_str()) else { return Ok(()) };
                let Some(session) = self.dock.input_session(self.docs, Some(id), &self.plugins) else { return Ok(()) };
                let Some((_, kind)) = self.dock.menu_window(&self.docs, &self.windows, &self.plugins, Some(id)) else { return Ok(()) };
                if session.app.controller_id != descriptor.controller_id || !semio_framework::resolve_window_actions(&session.app, kind).iter().any(|entry| entry.id == action && entry.in_palette && semio_framework::args_require_staged_form(&entry.args)) {
                    return Ok(());
                }
                self.windows.active_window_id = Some(id.into());
                self.windows.action_panel_folded.insert(id.into(), false);
                self.windows.action_panel_expanded.insert(id.into(), action.into());
                self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
            }
            _ => { self.as_actions().dispatch_action(descriptor).await?; }
        }
        Ok(())
    }

    /// 🍔️ Opens the menu `name` under `anchor`; `compact` opens one submenu per menu.
    pub async fn open_menu_bar(&mut self, name: &str, anchor: Rect) {
        let menus = self.docs.menu_bar_menus(self.dock.menu_window(&self.docs, &self.windows, &self.plugins, None), &self.chrome, &self.plugins, &self.prefs);
        let items = if Some(name) == menu_bar_control(SHELL_MENU_COMPACT_CONTROL_ID) {
            menus.into_iter().map(|menu| ContextMenuItem { id: format!("{SHELL_MENU_ROW_PREFIX}{}", menu.id), label: menu.label.to_owned(), children: menu_bar_rows(menu), ..Default::default() }).collect()
        } else {
            menus.into_iter().find(|menu| menu.id == name).map(menu_bar_rows).unwrap_or_default()
        };
        if items.is_empty() {
            return;
        }
        self.release_suggestion_search().await;
        self.input.context_menu = Some(ContextMenuState { x: anchor.x, y: anchor.y + anchor.h, items, active: vec![0], submenu_collapsed_at: None, scroll_offset: 0.0 });
        self.input.overlay_state = OverlayState::None;
    }

    /// ⌨️ `F10` enters the bar; `Left` and `Right` walk to the neighbouring menu while a menu of the bar is open. `true`
    /// when the key was one of these.
    pub async fn menu_bar_key(&mut self, action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, input: &InputState<ActionDescriptor>) -> bool {
        let buttons: Vec<(String, Rect)> = input.hits().iter().filter_map(|hit| hit.control_id.as_deref().and_then(menu_bar_control).map(|name| (name.to_owned(), hit.rect))).collect();
        let open = self.input.context_menu.as_ref().and_then(|menu| {
            let row = menu.items.first()?.id.strip_prefix(SHELL_MENU_ROW_PREFIX)?;
            (menu.active.len() == 1).then(|| row.split('.').next().unwrap_or(row).to_owned())
        });
        let next = match (action, open) {
            (semio_ui_wgpu_input::KeyAction::Function(10), None) if !modifiers.shift && !modifiers.ctrl && !modifiers.alt && !modifiers.meta => buttons.first(),
            (semio_ui_wgpu_input::KeyAction::ArrowLeft, Some(open)) => buttons.iter().position(|(name, _)| *name == open).and_then(|at| buttons.get((at + buttons.len() - 1) % buttons.len())),
            (semio_ui_wgpu_input::KeyAction::ArrowRight, Some(open)) => buttons.iter().position(|(name, _)| *name == open).and_then(|at| buttons.get((at + 1) % buttons.len())),
            _ => None,
        };
        let Some((name, anchor)) = next.cloned() else {
            return false;
        };
        self.open_menu_bar(&name, anchor).await;
        true
    }
}
