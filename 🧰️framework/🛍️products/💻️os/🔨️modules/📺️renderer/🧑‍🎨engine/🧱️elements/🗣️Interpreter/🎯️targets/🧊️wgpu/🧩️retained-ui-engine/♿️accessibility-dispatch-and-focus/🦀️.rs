//! ♿️ Accessibility dispatch and focus: the accessibility event dispatch, the select check and the retained node focus kind and identity. See [`super`].

use super::*;

//#region RetainedEngineCutover
pub fn dispatch_accessibility_event(window_id: &str, window_generation: u64, node_id: u64, node_key: &str, event: semio_ui_wgpu_events::AccessibilityUiEvent, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Option<Vec<semio_ui_wgpu_events::UiCommand>> {
    if accessibility_surface_access(window_id) != Some(AccessibilitySurfaceAccess::Interactive) {
        return None;
    }
    let text_editor = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        text_editor_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.key == node_key && scene_virtual_accessibility_node_id(&entry.key) == node_id)
    });
    if let Some(entry) = text_editor {
        match event {
            semio_ui_wgpu_events::AccessibilityUiEvent::Focus | semio_ui_wgpu_events::AccessibilityUiEvent::Activate => {
                let focus = UI_ENGINE.with(|cell| text_editor_focus_in(&cell.borrow(), window_id, window_generation, entry.scene_node, &entry.host_id))?;
                install_text_editor_focus(focus.clone());
                reset_text_editor_caret(&focus);
            }
            semio_ui_wgpu_events::AccessibilityUiEvent::Blur => {
                let focus = FOCUSED_TEXT_EDITOR.with(|cell| {
                    let mut focus = cell.borrow_mut();
                    if focus.as_ref().is_some_and(|focus| focus.window_id == window_id && focus.window_generation == window_generation && focus.node == entry.scene_node && focus.host_id == entry.host_id) {
                        return focus.take();
                    }
                    None
                });
                if let Some(focus) = focus {
                    blur_text_editor(&focus);
                }
            }
            semio_ui_wgpu_events::AccessibilityUiEvent::Value(value) => {
                let focus = UI_ENGINE.with(|cell| text_editor_focus_in(&cell.borrow(), window_id, window_generation, entry.scene_node, &entry.host_id))?;
                let outcome = with_live_text_editor(&focus, |scene| semio_renderer_wgpu_engine_text::text_editor::text_editor_replace_all_into(scene, &value, input));
                match outcome {
                    Some(Ok(_)) => {
                        reset_text_editor_caret(&focus);
                    }
                    Some(Err(fault)) => input.record_action_fault(fault),
                    None => return None,
                }
            }
        }
        return Some(Vec::new());
    }
    let table_editable = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        table_editable_text_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.cell.key == node_key && scene_virtual_accessibility_node_id(&entry.cell.key) == node_id)
    });
    if let Some(entry) = table_editable {
        match event {
            semio_ui_wgpu_events::AccessibilityUiEvent::Focus | semio_ui_wgpu_events::AccessibilityUiEvent::Activate => {
                let result = UI_ENGINE.with(|cell| focus_table_editable_text(&cell.borrow(), window_id, window_generation, entry.scene_node, &entry.host_id, entry.cell.target.clone(), input));
                if let Err(fault) = result {
                    input.record_action_fault(fault);
                }
            }
            semio_ui_wgpu_events::AccessibilityUiEvent::Blur => {
                let outcome = UI_ENGINE.with(|cell| commit_focused_table_editable_text_with_engine(&cell.borrow(), input));
                match outcome {
                    Some(Ok(semio_renderer_wgpu_scene_tables::TableEditableTextCommitOutcome::Conflict | semio_renderer_wgpu_scene_tables::TableEditableTextCommitOutcome::Publishing | semio_renderer_wgpu_scene_tables::TableEditableTextCommitOutcome::AwaitingEcho)) => {}
                    Some(Err(fault)) => input.record_action_fault(fault),
                    _ => clear_focused_table_editable_text(input),
                }
            }
            semio_ui_wgpu_events::AccessibilityUiEvent::Value(value) => {
                set_focused_table_editable_text_draft(window_id, entry.scene_node, &entry.host_id, &entry.cell.target.row_id, &entry.cell.target.column_id, &value);
                let outcome = UI_ENGINE.with(|cell| commit_focused_table_editable_text_with_engine(&cell.borrow(), input));
                if let Some(Err(fault)) = outcome {
                    input.record_action_fault(fault);
                }
            }
        }
        return Some(Vec::new());
    }
    let table_stepper = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        table_stepper_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.cell.key == node_key && scene_virtual_accessibility_node_id(&entry.cell.key) == node_id)
    });
    if let Some(entry) = table_stepper {
        match event {
            semio_ui_wgpu_events::AccessibilityUiEvent::Focus | semio_ui_wgpu_events::AccessibilityUiEvent::Activate => focus_table_stepper(window_id, window_generation, entry.scene_node, &entry.host_id, entry.cell.target),
            semio_ui_wgpu_events::AccessibilityUiEvent::Blur => {
                FOCUSED_TABLE_STEPPER.with(|cell| {
                    let mut focus = cell.borrow_mut();
                    if focus.as_ref().is_some_and(|focus| {
                        focus.window_id == window_id
                            && focus.window_generation == window_generation
                            && focus.node == entry.scene_node
                            && focus.host_id == entry.host_id
                            && focus.row_id == entry.cell.target.row_id
                            && focus.column_id == entry.cell.target.column_id
                    }) {
                        *focus = None;
                    }
                });
            }
            semio_ui_wgpu_events::AccessibilityUiEvent::Value(_) => {}
        }
        return Some(Vec::new());
    }
    let table_button = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        table_button_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.cell.key == node_key && scene_virtual_accessibility_node_id(&entry.cell.key) == node_id)
    });
    if let Some(entry) = table_button {
        if matches!(event, semio_ui_wgpu_events::AccessibilityUiEvent::Activate) {
            let outcome = UI_ENGINE.with(|cell| {
                let engine = cell.borrow();
                let retained = engine.tree(window_id).and_then(|tree| tree.node(entry.scene_node))?;
                let UiNode::ComponentScene(scene) = &retained.spec.0 else { return None };
                (scene.host_id == entry.host_id && scene.component_kind == semio_ui_declaration::ui::SurfaceKind::Table).then_some(())?;
                semio_renderer_wgpu_scene_tables::table_button_accessibility_activate(scene, &entry.cell.key, input)
            });
            match outcome {
                Some(Ok(())) => {}
                Some(Err(fault)) => input.record_action_fault(fault),
                None => return None,
            }
        }
        return Some(Vec::new());
    }
    let vfs_control = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        vfs_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.control.key == node_key && scene_virtual_accessibility_node_id(&entry.control.key) == node_id)
    });
    if let Some(entry) = vfs_control {
        let target = semio_renderer_wgpu_scene_state::VfsAccessibilityFocusTarget { row_id: entry.control.row_id, kind: entry.control.kind };
        match event {
            semio_ui_wgpu_events::AccessibilityUiEvent::Focus => focus_vfs_control(window_id, window_generation, entry.scene_node, &entry.host_id, target),
            semio_ui_wgpu_events::AccessibilityUiEvent::Activate => {
                focus_vfs_control(window_id, window_generation, entry.scene_node, &entry.host_id, target.clone());
                let outcome = UI_ENGINE.with(|cell| {
                    let engine = cell.borrow();
                    let retained = engine.tree(window_id).and_then(|tree| tree.node(entry.scene_node))?;
                    let UiNode::ComponentScene(scene) = &retained.spec.0 else { return None };
                    (scene.host_id == entry.host_id && scene.component_kind == semio_ui_declaration::ui::SurfaceKind::VirtualFileSystem).then_some(())?;
                    semio_renderer_wgpu_scene_text_vfs::vfs_accessibility_activate(scene, &target, input)
                });
                match outcome {
                    Some(Ok(())) => {}
                    Some(Err(fault)) => input.record_action_fault(fault),
                    None => return None,
                }
            }
            semio_ui_wgpu_events::AccessibilityUiEvent::Blur => {
                FOCUSED_VFS_CONTROL.with(|cell| {
                    let mut focus = cell.borrow_mut();
                    if focus.as_ref().is_some_and(|focus| focus.window_id == window_id && focus.window_generation == window_generation && focus.node == entry.scene_node && focus.host_id == entry.host_id && focus.target == target) {
                        *focus = None;
                    }
                });
            }
            semio_ui_wgpu_events::AccessibilityUiEvent::Value(_) => {}
        }
        return Some(Vec::new());
    }
    if let Some(host_id) = node_key.strip_suffix(".paint.images.toggle").filter(|_| scene_virtual_accessibility_node_id(node_key) == node_id) {
        if UI_ENGINE.with(|cell| cell.borrow().surface_generation(window_id)) != Some(window_generation) {
            return None;
        }
        if matches!(event, semio_ui_wgpu_events::AccessibilityUiEvent::Activate) {
            if let Some(notice) = semio_renderer_wgpu_scene_state::paint_image_notice(window_id, host_id) {
                crate::scene_interaction::press_paint_loading(input, window_id, window_generation, &notice.surface_key);
            }
        }
        return Some(Vec::new());
    }
    let map_retry = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        map_unavailable_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.key == node_key && scene_virtual_accessibility_node_id(&entry.key) == node_id)
    });
    if let Some(entry) = map_retry {
        if entry.retry && matches!(event, semio_ui_wgpu_events::AccessibilityUiEvent::Activate) {
            semio_renderer_wgpu_engine_board::tiled_map::retry_tiled_map(&entry.host_id);
        }
        return Some(Vec::new());
    }
    let map_chrome = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        map_chrome_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.key == node_key && scene_virtual_accessibility_node_id(&entry.key) == node_id)
    });
    if let Some(entry) = map_chrome {
        if matches!(event, semio_ui_wgpu_events::AccessibilityUiEvent::Activate) {
            semio_renderer_wgpu_scene_feeds::activate_map_chrome_node(&entry.host_id, &entry.node.part);
        }
        return Some(Vec::new());
    }
    if semio_renderer_wgpu_scene_state::canvas_text_accessibility().is_some_and(|field| {
        let key = semio_renderer_wgpu_ui_engine_dump::introspection::canvas_text_accessibility_key(&field.surface_id);
        key == node_key && scene_virtual_accessibility_node_id(&key) == node_id
    }) {
        if let semio_ui_wgpu_events::AccessibilityUiEvent::Value(value) = &event {
            semio_renderer_wgpu_scene_state::canvas_text_set_value(value, input);
        }
        return Some(Vec::new());
    }
    let outline_option = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        canvas_outline_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.key == node_key && scene_virtual_accessibility_node_id(&entry.key) == node_id)
    });
    if let Some(entry) = outline_option {
        match &event {
            semio_ui_wgpu_events::AccessibilityUiEvent::Focus => semio_renderer_wgpu_scene_render::set_canvas_outline_focus(Some((entry.host_id.clone(), entry.label.clone()))),
            semio_ui_wgpu_events::AccessibilityUiEvent::Blur => semio_renderer_wgpu_scene_render::set_canvas_outline_focus(None),
            _ => {}
        }
        if let (semio_ui_wgpu_events::AccessibilityUiEvent::Activate, Some(action)) = (&event, &entry.action) {
            if let Err(fault) = semio_renderer_wgpu_scene_state::write_scene_action(input, action) {
                input.record_action_fault(fault);
            }
        }
        return Some(Vec::new());
    }
    let block_list_control = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        block_list_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.control.key == node_key && scene_virtual_accessibility_node_id(&entry.control.key) == node_id)
    });
    if let Some(entry) = block_list_control {
        if matches!(event, semio_ui_wgpu_events::AccessibilityUiEvent::Activate) {
            let outcome = UI_ENGINE.with(|cell| {
                let engine = cell.borrow();
                let retained = engine.tree(window_id).and_then(|tree| tree.node(entry.scene_node))?;
                let UiNode::ComponentScene(scene) = &retained.spec.0 else { return None };
                (scene.host_id == entry.host_id && scene.component_kind == semio_ui_declaration::ui::SurfaceKind::BlockList).then_some(())?;
                semio_renderer_wgpu_scene_tables::block_list_accessibility_activate(scene, &entry.control.key, input)
            });
            match outcome {
                Some(Ok(())) => {}
                Some(Err(fault)) => input.record_action_fault(fault),
                None => return None,
            }
        }
        return Some(Vec::new());
    }
    let event_feed_control = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        event_feed_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.control.key == node_key && scene_virtual_accessibility_node_id(&entry.control.key) == node_id)
    });
    if let Some(entry) = event_feed_control {
        if matches!(event, semio_ui_wgpu_events::AccessibilityUiEvent::Activate) {
            let outcome = UI_ENGINE.with(|cell| {
                let engine = cell.borrow();
                let retained = engine.tree(window_id).and_then(|tree| tree.node(entry.scene_node))?;
                let UiNode::ComponentScene(scene) = &retained.spec.0 else { return None };
                (scene.host_id == entry.host_id && scene.component_kind == semio_ui_declaration::ui::SurfaceKind::EventFeed).then_some(())?;
                semio_renderer_wgpu_scene_feeds::event_feed_accessibility_activate(scene, &entry.control.key, input)
            });
            match outcome {
                Some(Ok(())) => {}
                Some(Err(fault)) => input.record_action_fault(fault),
                None => return None,
            }
        }
        return Some(Vec::new());
    }
    let graph_timeline_control = UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        if engine.surface_generation(window_id) != Some(window_generation) {
            return None;
        }
        graph_timeline_accessibility_entries(engine.tree(window_id)?).into_iter().find(|entry| entry.control.key == node_key && scene_virtual_accessibility_node_id(&entry.control.key) == node_id)
    });
    if let Some(entry) = graph_timeline_control {
        if matches!(event, semio_ui_wgpu_events::AccessibilityUiEvent::Activate) {
            let outcome = UI_ENGINE.with(|cell| {
                let engine = cell.borrow();
                let retained = engine.tree(window_id).and_then(|tree| tree.node(entry.scene_node))?;
                let UiNode::ComponentScene(scene) = &retained.spec.0 else { return None };
                (scene.host_id == entry.host_id && scene.component_kind == semio_ui_declaration::ui::SurfaceKind::GraphTimeline).then_some(())?;
                semio_renderer_wgpu_scene_feeds::graph_timeline_accessibility_activate(scene, &entry.control.key, input)
            });
            match outcome {
                Some(Ok(())) => {}
                Some(Err(fault)) => input.record_action_fault(fault),
                None => return None,
            }
        }
        return Some(Vec::new());
    }
    let (mut commands, clock) = UI_ENGINE.with(|cell| {
        let mut engine = cell.borrow_mut();
        let clock = stamp_window_clock(&mut engine, window_id);
        let dispatched = engine.dispatch_accessibility_event(window_id, window_generation, node_id, node_key, event)?;
        let mut commands = engine.drain_commands();
        commands.extend(dispatched);
        Some((commands, clock))
    })?;
    apply_window_clock_caret(window_id, clock.as_ref());
    apply_ui_commands(&mut commands, None, input);
    Some(commands)
}

/// ⌨️ Whether the visible surface `window_id` holds a Tab stop, which makes it a keyboard area of the shell.
pub fn retained_surface_has_tab_stop(window_id: &str) -> bool {
    (accessibility_surface_access(window_id) == Some(AccessibilitySurfaceAccess::Interactive)) && UI_ENGINE.with(|cell| cell.borrow().has_tab_stop(window_id))
}

/// ⌨️ One [`semio_ui_wgpu_events::FocusMotion`] inside `window_id`; the flag says whether it reached a target there.
pub fn retained_focus_step(window_id: &str, motion: semio_ui_wgpu_events::FocusMotion, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> (bool, Vec<semio_ui_wgpu_events::UiCommand>) {
    if accessibility_surface_access(window_id) == Some(AccessibilitySurfaceAccess::ReadOnly) { return (false, Vec::new()); }
    let (inside, mut commands, clock) = UI_ENGINE.with(|cell| {
        let mut engine = cell.borrow_mut();
        let clock = stamp_window_clock(&mut engine, window_id);
        let mut commands = engine.drain_commands();
        let (inside, stepped) = engine.step_focus(window_id, motion);
        commands.extend(stepped);
        (inside, commands, clock)
    });
    apply_window_clock_caret(window_id, clock.as_ref());
    apply_ui_commands(&mut commands, None, input);
    (inside, commands)
}

/// ⎋️ Whether `Escape` belongs to the content of `window_id` alone.
pub fn retained_escape_holds(window_id: &str) -> bool {
    UI_ENGINE.with(|cell| cell.borrow().escape_holds(window_id))
}

/// ⌨️ Whether the node keeps modified chords for itself: a text field or number stepper, a tree row or a table row. Every
/// other control leaves them to the app, as React's controls do.
pub fn retained_node_keeps_chords(window_id: &str, node_id: NodeId) -> bool {
    UI_ENGINE.with(|cell| {
        cell.borrow().tree(window_id).is_some_and(|tree| {
            tree.authored_tree_item(node_id).is_some() || tree.node(node_id).is_some_and(|node| matches!(node.spec.0, UiNode::Input(_) | UiNode::NumberStepper(_) | UiNode::Stack(_) | UiNode::Table(_)))
        })
    })
}

/// 🔍️ Allows Find to take a clean table input or refocus its published query without interrupting IME.
pub fn retained_focus_yields_tool_find(window_id: &str, node_id: NodeId, query: bool) -> bool {
    UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        let Some(tree) = engine.tree(window_id) else { return false };
        let Some(node) = tree.node(node_id) else { return false };
        match &node.spec.0 {
            UiNode::Input(input) if input.input_kind == "text" => {
                let Some(edit) = node.state.edit.as_ref().filter(|edit| edit.composition.is_none()) else { return false };
                if query { return true; }
                let Some(document) = tree.document() else { return false };
                let Some(row) = node.parent.and_then(|id| tree.document_id(id)).and_then(|id| document.record(id)) else { return false };
                matches!(&row.component, ui_contract::Component::TableRow(_))
                    && !node.state.submitted_edit
                    && semio_ui_wgpu_events::editable_value(&node.spec.0).as_deref() == Some(edit.text.as_str())
            }
            UiNode::Input(_) | UiNode::NumberStepper(_) | UiNode::Select(_) | UiNode::IconSelect(_) => false,
            _ => !query,
        }
    })
}

/// 🖼️ The window-local rect of a focused scene surface that shows keyboard focus; `None` for every other node.
/// Scene painters draw no ring of their own, so the shell draws it around this rect.
pub fn retained_focused_scene_rect(window_id: &str, node_id: NodeId) -> Option<semio_ui_theme::geometry::Rect> {
    UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        let tree = engine.tree(window_id)?;
        let node = tree.node(node_id)?;
        (matches!(node.spec.0, UiNode::ComponentScene(_)) && node.flags.contains(semio_ui_retained_tree::tree::NodeFlags::FOCUSED) && node.flags.contains(semio_ui_retained_tree::tree::NodeFlags::FOCUS_VISIBLE)).then(|| semio_ui_wgpu_events::node_abs_rect(tree, node_id))?
    })
}

/// ⌨️ Whether `Space` operates the node, as it operates a native button, toggle, select, picker, tree row or disclosure.
pub fn retained_node_presses_on_space(window_id: &str, node_id: NodeId) -> bool {
    UI_ENGINE.with(|cell| {
        cell.borrow().tree(window_id).is_some_and(|tree| {
            tree.authored_tree_item(node_id).is_some()
                || tree.disclosure_is_interactive(node_id)
                || tree.node(node_id).is_some_and(|node| match &node.spec.0 {
                    UiNode::Button(_) | UiNode::Toggle(_) | UiNode::Select(_) => true,
                    UiNode::Input(input) => matches!(input.input_kind.as_str(), "date" | "color"),
                    _ => false,
                })
        })
    })
}

pub fn retained_node_is_select(window_id: &str, node_id: NodeId) -> bool {
    UI_ENGINE.with(|cell| cell.borrow().tree(window_id).and_then(|tree| tree.node(node_id)).is_some_and(|node| matches!(node.spec.0, UiNode::Select(_))))
}

/// 🌳️ Whether the node is a tree item row — the focus that reads printable characters and Space as keys (typeahead, selection) instead of text.
pub fn retained_node_is_tree_row(window_id: &str, node_id: NodeId) -> bool {
    UI_ENGINE.with(|cell| cell.borrow().tree(window_id).is_some_and(|tree| tree.authored_tree_item(node_id).is_some()))
}

/// ✏️ Whether the node is a tree row that binds a rename (`Trigger::Commit`).
pub fn retained_node_is_renamable(window_id: &str, node_id: semio_ui_arena::NodeId) -> bool {
    retained_node_is_tree_row(window_id, node_id) && UI_ENGINE.with(|cell| cell.borrow().tree(window_id).is_some_and(|tree| tree.node(node_id).and_then(|node| node.intent.as_ref()).is_some_and(|bindings| bindings.binds(ui_contract::Trigger::Commit))))
}

/// ✏️ Whether the node is a tree row whose inline name field is open.
pub fn retained_node_is_renaming(window_id: &str, node_id: semio_ui_arena::NodeId) -> bool {
    retained_node_is_tree_row(window_id, node_id) && UI_ENGINE.with(|cell| cell.borrow().tree(window_id).is_some_and(|tree| tree.node(node_id).is_some_and(|node| node.state.edit.is_some())))
}

/// 🧩️ Closed component kind retained with a focused reconciliation key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetainedNodeFocusKind {
    Stack,
    Text,
    Button,
    Separator,
    Input,
    Select,
    Toggle,
    KeyValue,
    Slider,
    NumberStepper,
    Ring,
    IconSelect,
    Progress,
    Field,
    Section,
    Group,
    CardStack,
    OverviewCard,
    Tree,
    Image,
    ComponentScene,
    ExternalSlot,
    Table,
}

impl RetainedNodeFocusKind {
    fn from_node(node: &UiNode) -> Self {
        match node {
            UiNode::Stack(_) => Self::Stack,
            UiNode::Text(_) => Self::Text,
            UiNode::Button(_) => Self::Button,
            UiNode::Separator(_) => Self::Separator,
            UiNode::Input(_) => Self::Input,
            UiNode::Select(_) => Self::Select,
            UiNode::Toggle(_) => Self::Toggle,
            UiNode::KeyValue(_) => Self::KeyValue,
            UiNode::Slider(_) => Self::Slider,
            UiNode::NumberStepper(_) => Self::NumberStepper,
            UiNode::Ring(_) => Self::Ring,
            UiNode::IconSelect(_) => Self::IconSelect,
            UiNode::Progress(_) => Self::Progress,
            UiNode::Field(_) => Self::Field,
            UiNode::Section(_) => Self::Section,
            UiNode::Group(_) => Self::Group,
            UiNode::CardStack(_) => Self::CardStack,
            UiNode::OverviewCard(_) => Self::OverviewCard,
            UiNode::Tree(_) => Self::Tree,
            UiNode::Table(_) => Self::Table,
            UiNode::Image(_) => Self::Image,
            UiNode::ComponentScene(_) => Self::ComponentScene,
            UiNode::ExternalSlot(_) => Self::ExternalSlot,
        }
    }
}

/// 🔑️ Captures the reconciliation key and component kind held by a focused retained node.
pub fn retained_node_focus_identity(window_id: &str, node_id: NodeId) -> Option<(semio_ui_retained_tree::tree::NodeKey, RetainedNodeFocusKind)> {
    UI_ENGINE.with(|cell| cell.borrow().tree(window_id).and_then(|tree| tree.node(node_id)).map(|node| (node.key.clone(), RetainedNodeFocusKind::from_node(&node.spec.0))))
}

/// 🎯️ Rejects stale node generations, replacement component kinds, and hidden surfaces before retained keyboard dispatch.
pub fn retained_node_has_visible_focus(window_id: &str, node_id: NodeId, expected_key: &semio_ui_retained_tree::tree::NodeKey, expected_kind: RetainedNodeFocusKind) -> bool {
    (accessibility_surface_access(window_id) == Some(AccessibilitySurfaceAccess::Interactive))
        && UI_ENGINE.with(|cell| {
            let engine = cell.borrow();
            engine.window_has_focus(window_id) && engine.tree(window_id).and_then(|tree| tree.node(node_id)).is_some_and(|node| &node.key == expected_key && RetainedNodeFocusKind::from_node(&node.spec.0) == expected_kind)
        })
}
/// ✏️ One control a tree row holds, as the retained document describes it: the key its author gave it, the document node id an accessibility event addresses it by, the kind name the row-control law reads (`text`, `longText`, `number`, `date`, `color`, `file` for an input; `button`, `toggle`, `select`, `slider`, `stepper` or `other`) and whether it is disabled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedRowControl {
    pub key: String,
    pub node_id: u64,
    pub kind: String,
    pub disabled: bool,
}

/// ✏️ The controls of one tree row in row order (a nested row's controls are its own), with the window that presents the row and the generation an accessibility event must carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedRowControls {
    pub window_id: String,
    pub window_generation: u64,
    pub controls: Vec<RetainedRowControl>,
}

fn row_control_kind(component: &ui_contract::Component) -> &'static str {
    match component {
        ui_contract::Component::Input(input) => match input.kind {
            ui_contract::InputKind::Text => "text",
            ui_contract::InputKind::LongText => "longText",
            ui_contract::InputKind::Number => "number",
            ui_contract::InputKind::Date => "date",
            ui_contract::InputKind::Color => "color",
            ui_contract::InputKind::File => "file",
            ui_contract::InputKind::Email => "email",
            ui_contract::InputKind::Url => "url",
            ui_contract::InputKind::Tel => "tel",
            ui_contract::InputKind::Time => "time",
            ui_contract::InputKind::DateTime => "dateTime",
        },
        ui_contract::Component::Button(_) => "button",
        ui_contract::Component::Toggle(_) => "toggle",
        ui_contract::Component::Select(_) => "select",
        ui_contract::Component::Slider(_) => "slider",
        ui_contract::Component::NumberStepper(_) => "stepper",
        _ => "other",
    }
}

/// 🔎️ The controls of `row_key` in the exact retained window; `None` while that window does not present it. Backs the `focusRowControl` verb; the rule that picks the cell is [`semio_framework::plan_row_control_focus`].
pub fn retained_row_controls(window_id: &str, row_key: &str) -> Option<RetainedRowControls> {
    UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        let window_generation = engine.surface_generation(window_id)?;
        let document = engine.tree(window_id)?.document()?;
        let row = document.nodes.values().find(|record| record.key.as_str() == row_key && matches!(record.component, ui_contract::Component::TreeItem(_)))?;
        let mut controls = Vec::new();
        let mut pending = vec![(row.id, 0usize)];
        while let Some((id, depth)) = pending.pop() {
            let Some(record) = document.record(id) else { continue };
            if depth > 0 && matches!(record.component, ui_contract::Component::TreeItem(_)) {
                continue;
            }
            if depth > 0 && !matches!(record.component, ui_contract::Component::Container(_)) {
                controls.push(RetainedRowControl { key: record.key.as_str().to_string(), node_id: record.id.0, kind: row_control_kind(&record.component).to_string(), disabled: record.disabled });
            }
            let children: Vec<_> = record.children.iter().map(|child| *child).collect();
            pending.extend(children.into_iter().rev().map(|child| (child, depth + 1)));
        }
        Some(RetainedRowControls { window_id: window_id.to_string(), window_generation, controls })
    })
}

/// ☑️ The `(domain, granularity)` the tree row `row_key` is picked with; `None` for a row of a plain tree.
pub fn retained_tree_row_pick(row_key: &str) -> Option<(String, String)> {
    UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        engine.window_ids().collect::<Vec<_>>().into_iter().find_map(|window_id| {
            let document = engine.tree(window_id)?.document()?;
            document.nodes.values().find_map(|tree| {
                let ui_contract::Component::Tree(props) = &tree.component else { return None };
                let domain = props.interaction_domain.as_ref()?;
                let mut pending: Vec<_> = tree.children.iter().copied().collect();
                while let Some(id) = pending.pop() {
                    let Some(record) = document.record(id) else { continue };
                    if let ui_contract::Component::TreeItem(item) = &record.component {
                        if record.key.as_str() == row_key {
                            return item.granularity.as_ref().map(|granularity| (domain.as_str().to_string(), granularity.as_str().to_string()));
                        }
                    }
                    pending.extend(record.children.iter().copied());
                }
                None
            })
        })
    })
}

/// ⌨️ The authored key of the tree row that holds the keyboard focus of `window_id`: `Some` while the focused node is a tree row itself, `None` when it is a control inside a row (that control owns the key) or anything else.
pub fn retained_focused_row_key(window_id: &str, node_id: NodeId) -> Option<String> {
    UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        let tree = engine.tree(window_id)?;
        let record = tree.document()?.record(tree.document_id(node_id)?)?;
        matches!(record.component, ui_contract::Component::TreeItem(_)).then(|| record.key.as_str().to_string())
    })
}

//#endregion RetainedEngineCutover

#[cfg(test)]
mod read_only_access_tests {
    use super::*;
    use semio_renderer_wgpu_ui_engine_dump::chrome_ledger::{begin_accessibility_visible_documents, note_accessibility_document, publish_accessibility_visible_documents, AccessibilitySurfaceAccess};

    #[test]
    fn read_only_surface_refuses_every_accessibility_and_keyboard_entry() {
        let surface = "read-only-staged-pane";
        begin_accessibility_visible_documents();
        note_accessibility_document(surface, AccessibilitySurfaceAccess::ReadOnly);
        publish_accessibility_visible_documents();
        let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
        for event in [
            semio_ui_wgpu_events::AccessibilityUiEvent::Focus,
            semio_ui_wgpu_events::AccessibilityUiEvent::Blur,
            semio_ui_wgpu_events::AccessibilityUiEvent::Activate,
            semio_ui_wgpu_events::AccessibilityUiEvent::Value("draft".into()),
        ] {
            assert!(dispatch_accessibility_event(surface, 1, 1, "control", event, &mut input).is_none());
        }
        assert!(!retained_surface_has_tab_stop(surface));
        let (focused, commands) = retained_focus_step(surface, semio_ui_wgpu_events::FocusMotion::Next, &mut input);
        assert!(!focused && commands.is_empty());
        begin_accessibility_visible_documents();
        publish_accessibility_visible_documents();
    }
}
