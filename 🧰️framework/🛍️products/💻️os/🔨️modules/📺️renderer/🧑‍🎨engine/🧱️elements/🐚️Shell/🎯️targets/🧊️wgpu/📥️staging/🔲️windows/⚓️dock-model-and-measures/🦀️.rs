//! 🔲️ `shell-windows` staging of `dock-model-and-measures`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellLifecycle
//#region 📏️WindowMeasures

/// 📏️ Projects general window measures into a compact retained Tree with one labelled row per
/// measure. Controls preserve their original keys and action bindings; groups retain disclosure
/// and their optional inline header slider. Utility-scoped groups belong to the utility rail.
/// See `🧑‍🎨engine/🧫️fixtures/📏️window-measures/🔣️.json`.
pub fn window_measures_overlay_records(window_id: &str, measures: &[WindowMeasure], active_utility_id: Option<&str>) -> Result<Option<Vec<ui_contract::UiNodeRecord>>, String> {
    let measures: Vec<WindowMeasure> = measures.iter().filter(|measure| !matches!(measure, WindowMeasure::Group { id, .. } if id == semio_ui_declaration::layout::CATALOGUE_MEASURE_ID)).cloned().collect();
    let partition = semio_ui_declaration::layout::partition_window_measures(&measures, active_utility_id)
        .map_err(|measure| format!("window '{window_id}' authored more than {} measures, refused at {measure:?}", semio_ui_declaration::layout::WINDOW_MEASURE_PARTITION_CAPACITY))?;
    if partition.general.is_empty() {
        return Ok(None);
    }
    let mut projection = WindowMeasuresProjection { window_id, records: Vec::new() };
    let root = projection.reserve();
    let section = projection.reserve();
    let mut children = ui_contract::UiNodeChildren::default();
    for measure in partition.general.iter() {
        if let Some(child) = projection.measure(measure)? {
            children.try_push(child).map_err(|_| format!("window '{window_id}' measures exceed one overlay document"))?;
        }
    }
    projection.place(
        section,
        format!("{window_id}/measures.rows"),
        ui_contract::Component::TreeSection(ui_contract::TreeSectionProps { label: None, default_open: Some(true), header_toolbar: None, window: None }),
        MeasureRecord { children, ..MeasureRecord::default() },
    )?;
    let mut children = ui_contract::UiNodeChildren::default();
    children.try_push(section).map_err(|_| "measure tree admits its section".to_string())?;
    projection.place(
        root,
        semio_framework::UiRefreshSection::Measures.body_key().to_string(),
        ui_contract::Component::Tree(ui_contract::TreeProps { presentation: ui_contract::TreePresentation::Compact, interaction_domain: None }),
        MeasureRecord { children, ..MeasureRecord::default() },
    )?;
    projection.records.into_iter().collect::<Option<Vec<_>>>().map(Some).ok_or_else(|| format!("window '{window_id}' measures projection left a reserved record unplaced"))
}

/// 🧩️ Everything a measure record carries beside its key and component.
#[derive(Default)]
struct MeasureRecord {
    pub children: ui_contract::UiNodeChildren,
    pub bindings: ui_contract::UiNodeBindings,
    pub activity: ui_contract::Activity,
    pub disabled: bool,
    pub label: Option<ui_contract::Label>,
}

/// 🌳️ One overlay document under construction: ids are reserved pre-order and filled once a node's
/// children exist, so the published record order is parent-first.
struct WindowMeasuresProjection<'a> {
    pub window_id: &'a str,
    pub records: Vec<Option<ui_contract::UiNodeRecord>>,
}

impl WindowMeasuresProjection<'_> {
    pub fn reserve(&mut self) -> ui_contract::UiNodeId {
        self.records.push(None);
        ui_contract::UiNodeId(self.records.len() as u64)
    }

    pub fn place(&mut self, id: ui_contract::UiNodeId, key: String, component: ui_contract::Component, record: MeasureRecord) -> Result<ui_contract::UiNodeId, String> {
        if self.records.len() > ui_contract::UI_DOCUMENT_NODES {
            return Err(format!("window '{}' measures exceed {} overlay nodes", self.window_id, ui_contract::UI_DOCUMENT_NODES));
        }
        let key = UiText::try_from_string(key).map_err(|key| format!("measure key '{key}' exceeds the retained contract"))?;
        let MeasureRecord { children, bindings, activity, disabled, label } = record;
        self.records[(id.0 - 1) as usize] = Some(ui_contract::UiNodeRecord {
            id,
            key,
            component,
            layout: ui_contract::LayoutSpec::Stack(ui_contract::StackLayout { axis: ui_contract::Axis::Vertical, gap: ui_contract::SpaceToken::None, ..Default::default() }),
            style: Default::default(),
            activity,
            disabled,
            transition: None,
            accessibility: ui_contract::AccessibilitySpec { label, ..Default::default() },
            bindings,
            menu: None,
            children,
        });
        Ok(id)
    }

    pub fn control(&mut self, id: &str, label: Option<&str>, component: ui_contract::Component, record: MeasureRecord) -> Result<ui_contract::UiNodeId, String> {
        let key = format!("{}/{id}", self.window_id);
        let row = self.reserve();
        let control = self.reserve();
        let row_label = label.map(measure_label).or_else(|| record.label.clone()).unwrap_or_else(|| measure_label(""));
        self.place(control, key.clone(), component, record)?;
        let mut children = ui_contract::UiNodeChildren::default();
        children.try_push(control).map_err(|_| "measure row admits its control".to_string())?;
        self.place(row, format!("{key}.row"), measure_tree_item(row_label.clone(), None), MeasureRecord { children, label: Some(row_label), ..MeasureRecord::default() })
    }

    pub fn measure(&mut self, measure: &WindowMeasure) -> Result<Option<ui_contract::UiNodeId>, String> {
        match measure {
            WindowMeasure::Number { id, label, value, min, max, step, loading, waiting, disabled, on_change, .. } => {
                let input = ui_contract::InputProps { kind: ui_contract::InputKind::Number, value: UiText::clipped(&value.to_string()), placeholder: None, commit: Some(UiText::clipped("blur")), min: *min, max: *max, step: *step, accept: None, precision: None, ..Default::default() };
                let record = MeasureRecord {
                    bindings: measure_bindings(ui_contract::Trigger::Commit, on_change, None)?,
                    activity: measure_activity(*loading, *waiting),
                    disabled: disabled.unwrap_or(false),
                    label: label.as_deref().map(measure_label),
                    ..MeasureRecord::default()
                };
                self.control(id, label.as_deref(), ui_contract::Component::Input(input), record).map(Some)
            }
            WindowMeasure::Slider { id, label, value, min, max, step, loading, waiting, disabled, on_change, .. } => {
                let record = MeasureRecord {
                    bindings: measure_bindings(ui_contract::Trigger::Change, on_change, None)?,
                    activity: measure_activity(*loading, *waiting),
                    disabled: disabled.unwrap_or(false),
                    label: label.as_deref().map(measure_label),
                    ..MeasureRecord::default()
                };
                self.control(id, label.as_deref(), measure_slider(*value, *min, *max, *step, None), record).map(Some)
            }
            WindowMeasure::Select { id, label, value, items, on_change } => {
                let mut options = UiFixedList::default();
                for item in items {
                    options.try_push(ui_contract::SelectItem { value: UiText::clipped(&item.value), label: measure_label(&item.label) }).map_err(|_| format!("measure '{id}' has more options than one select admits"))?;
                }
                let record = MeasureRecord { bindings: measure_bindings(ui_contract::Trigger::Change, on_change, None)?, label: label.as_deref().map(measure_label), ..MeasureRecord::default() };
                self.control(id, label.as_deref(), ui_contract::Component::Select(ui_contract::SelectProps { value: UiText::clipped(value), items: options, placeholder: None, appearance: ui_contract::SelectAppearance::Menu }), record).map(Some)
            }
            WindowMeasure::Action { id, icon_id, label, on_activate } => {
                let record = MeasureRecord { bindings: measure_bindings(ui_contract::Trigger::Activate, on_activate, None)?, label: Some(measure_label(label)), ..MeasureRecord::default() };
                self.control(id, Some(label), ui_contract::Component::Button(ui_contract::ButtonProps { icon: UiText::clipped(icon_id.as_str()), label: measure_label(label) }), record).map(Some)
            }
            WindowMeasure::Toggle { id, icon_id, label, pressed, text, on_change } => {
                let toggle = ui_contract::ToggleProps { appearance: ui_contract::ToggleAppearance::Checkbox, on: *pressed, icon: UiText::clipped(icon_id.as_str()), text: text.as_deref().map(measure_label) };
                let record =
                    MeasureRecord { bindings: measure_bindings(ui_contract::Trigger::Change, on_change, Some(("pressed", semio_framework_value::DslValue::Bool(!pressed))))?, label: label.as_deref().or(text.as_deref()).map(measure_label), ..MeasureRecord::default() };
                self.control(id, label.as_deref(), ui_contract::Component::Toggle(toggle), record).map(Some)
            }
            WindowMeasure::Group { id, label, default_open, value, min, max, step, loading, waiting, on_change, children, .. } => {
                let key = format!("{}/{id}", self.window_id);
                let section = self.reserve();
                let mut ids = ui_contract::UiNodeChildren::default();
                if let (Some(value), Some(on_change)) = (value, on_change) {
                    let header = self.reserve();
                    let record = MeasureRecord { bindings: measure_bindings(ui_contract::Trigger::Change, on_change, None)?, activity: measure_activity(*loading, *waiting), label: Some(measure_label(label)), ..MeasureRecord::default() };
                    ids.try_push(self.place(header, format!("{key}.header-slider"), measure_slider(*value, min.unwrap_or(0.0), max.unwrap_or(1.0), *step, None), record)?).map_err(|_| format!("measure group '{id}' exceeds one overlay document"))?;
                }
                for child in children {
                    if let Some(child) = self.measure(child)? {
                        ids.try_push(child).map_err(|_| format!("measure group '{id}' exceeds one overlay document"))?;
                    }
                }
                let record = MeasureRecord { children: ids, activity: measure_activity(*loading, *waiting), label: Some(measure_label(label)), ..MeasureRecord::default() };
                self.place(section, format!("{key}.row"), measure_tree_item(measure_label(label), Some(default_open.unwrap_or(false))), record).map(Some)
            }
        }
    }
}

impl WindowState {
    /// 🎬️ Installs one canonical engagements section and retires its transport lease before the
    /// shell republishes Actions/Search bodies. A malformed payload reports a fault and preserves
    /// the last valid snapshot.
    pub fn install_window_engagements_section(&mut self, document: UiDocumentLease, window_ids: &[&str], faults: &mut Vec<(String, String, semio_renderer_wgpu_program_bridge::ProgramFault)>, docs: &mut DocumentState) -> Result<bool, String> {
        let body_key = semio_framework::UiRefreshSection::Engagements.body_key();
        let engagements = semio_renderer_wgpu_program_bridge::window_engagements_from_section(&document);
        docs.retire_one_surface_document(Some(document))?;
        match engagements {
            Ok(engagements) => {
                let current = &self.window_engagements;
                self.engagement_inputs.retain(|window_id, _| {
                    if !window_ids.contains(&window_id.as_str()) { return true; }
                    let Some(before) = current.get(window_id) else { return false };
                    let Some(after) = engagements.get(window_id) else { return false };
                    before.session_active.unwrap_or(false) == after.session_active.unwrap_or(false)
                        && matches!((&before.input, &after.input), (Some(previous), Some(next)) if previous.id == next.id)
                });
                self.window_engagements.retain(|window_id, _| !window_ids.contains(&window_id.as_str()));
                self.window_engagements.extend(engagements.into_iter().filter(|(window_id, _)| window_ids.contains(&window_id.as_str())));
                Ok(true)
            }
            Err(error) => {
                faults.push((body_key.to_string(), body_key.to_string(), error.into()));
                Ok(false)
            }
        }
    }

    /// 🎬️ Reads the canonical reserved engagements surface on either ProgramBridge backend.
    pub async fn refresh_window_engagements(&mut self, program: &ProgramBridgeEntry, instance_id: u32, view_state: &ViewModel, read_ahead: Option<Result<UiDocumentLease, semio_renderer_wgpu_program_bridge::ProgramFault>>, faults: &mut Vec<(String, String, semio_renderer_wgpu_program_bridge::ProgramFault)>, docs: &mut DocumentState) -> Result<bool, String> {
        let body_key = semio_framework::UiRefreshSection::Engagements.body_key();
        let section = match read_ahead {
            Some(section) => section,
            None => program.window_engagements_section(instance_id, view_state).await,
        };
        match section {
            Ok(document) => {
                let windows: Vec<_> = view_state.window_instances.iter().map(|window| window.id.as_str()).collect();
                self.install_window_engagements_section(document, &windows, faults, docs)
            }
            Err(error) => {
                faults.push((body_key.to_string(), body_key.to_string(), error.into()));
                Ok(false)
            }
        }
    }

    /// 📏️ Reads the instance's reserved measures surface once per refresh and republishes every live
    /// window instance's Measures overlay document. A window whose measures fail to project keeps no
    /// overlay and reports a surface fault instead of blanking the refresh.
    pub async fn refresh_window_measures(
        &mut self,
        program: &ProgramBridgeEntry,
        instance_id: u32,
        view_state: &ViewModel,
        read_ahead: Option<Result<UiDocumentLease, semio_renderer_wgpu_program_bridge::ProgramFault>>,
        windows: &[String],
        faults: &mut Vec<(String, String, semio_renderer_wgpu_program_bridge::ProgramFault)>, docs: &mut DocumentState
    ) -> Result<(), String> {
        let body_key = semio_framework::UiRefreshSection::Measures.body_key();
        let section = match read_ahead {
            Some(section) => section,
            None => program.window_measures_section(instance_id, view_state).await,
        };
        let measures = match section {
            Ok(document) => {
                let measures = semio_renderer_wgpu_program_bridge::window_measures_from_section(&document).map_err(semio_renderer_wgpu_program_bridge::ProgramFault::from);
                docs.retire_one_surface_document(Some(document))?;
                measures
            }
            Err(error) => Err(error),
        };
        let measures = measures.unwrap_or_else(|error| {
            faults.push((body_key.to_string(), body_key.to_string(), error.into()));
            HashMap::new()
        });
        let stale: Vec<String> = docs.window_measures_documents.keys().filter(|window_id| !windows.contains(window_id)).cloned().collect();
        for window_id in stale.into_iter().chain(windows.iter().cloned()) {
            let previous = docs.window_measures_documents.remove(&window_id);
            docs.retire_one_surface_document(previous)?;
            if !windows.contains(&window_id) {
                continue;
            }
            let published = measures.get(&window_id).into_iter().flatten().find_map(|measure| match measure {
                WindowMeasure::Group { id, children, .. } if id == semio_ui_declaration::layout::CATALOGUE_MEASURE_ID => Some(children.clone()),
                _ => None,
            });
            match published {
                Some(categories) => self.window_catalogues.insert(window_id.clone(), categories),
                None => self.window_catalogues.remove(&window_id),
            };
            let surface = window_measures_surface_id(&window_id);
            match self.publish_window_measures(&window_id, &surface, measures.get(&window_id).map_or(&[], Vec::as_slice)) {
                Ok(Some(document)) => {
                    docs.window_measures_documents.insert(window_id, document);
                }
                Ok(None) => {}
                Err(error) => faults.push((surface, body_key.to_string(), error.into())),
            }
        }
        Ok(())
    }

    /// 🛠️ Reads the instance's reserved TOOLS section once per refresh into
    /// [`ShellState::tool_measures`] — the wgpu twin of React's `toolMeasuresByToolId` ref, which its
    /// `buildToolTabs` `resolveTree` reads fresh at render time. A read failure reports a surface
    /// fault and leaves the previous roster rather than blanking every armed tool's options.
    pub async fn refresh_tool_measures(&mut self, program: &ProgramBridgeEntry, instance_id: u32, view_state: &ViewModel, read_ahead: Option<Result<UiDocumentLease, semio_renderer_wgpu_program_bridge::ProgramFault>>, faults: &mut Vec<(String, String, semio_renderer_wgpu_program_bridge::ProgramFault)>, docs: &mut DocumentState) -> Result<(), String> {
        let body_key = semio_framework::UiRefreshSection::Tools.body_key();
        let section = match read_ahead {
            Some(section) => section,
            None => program.tool_measures_section(instance_id, view_state).await,
        };
        let measures = match section {
            Ok(document) => {
                let measures = semio_renderer_wgpu_program_bridge::tool_measures_from_section(&document).map_err(semio_renderer_wgpu_program_bridge::ProgramFault::from);
                docs.retire_one_surface_document(Some(document))?;
                measures
            }
            Err(error) => Err(error),
        };
        match measures {
            Ok(measures) => self.tool_measures = measures,
            Err(error) => faults.push((body_key.to_string(), body_key.to_string(), error.into())),
        }
        Ok(())
    }

    /// 🧾️ One window's overlay document, minted through the engine's own ingress-generation rule
    /// keyed on the projected content, so an unchanged overlay pays no ingress.
    pub fn publish_window_measures(&mut self, window_id: &str, surface: &str, measures: &[WindowMeasure]) -> Result<Option<UiDocumentLease>, String> {
        let Some(records) = window_measures_overlay_records(window_id, measures, self.active_utility_for_window(window_id))? else { return Ok(None) };
        self.publish_surface_records(surface, records).map(Some)
    }

    /// 🧾️ Mints one SHELL-OWNED retained document from already-projected records: the revision is the
    /// content's own hash, so republishing an unchanged body answers `Published` and pays no ingress.
    /// Every shell-owned panel (the Measures overlay, the Command dock, Settings' five leaves, the Tool
    /// leaves, the Marketplace leaf) goes through this one ingress.
    pub fn publish_surface_records(&mut self, surface: &str, records: Vec<ui_contract::UiNodeRecord>) -> Result<UiDocumentLease, String> {
        let revision = {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            serde_json::to_string(&records).map_err(|error| error.to_string())?.hash(&mut hasher);
            hasher.finish()
        };
        let generation = semio_ui_wgpu_engine_surface::ui_document_ingress_generation(self.window_measures_minted.get(surface).copied(), revision);
        self.window_measures_minted.insert(surface.to_string(), (revision, generation));
        let identity = ui_contract::UiDocumentAssemblyIdentity { generation, revision: ui_contract::UiRevision(revision), root: Some(ui_contract::UiNodeId(1)), layout_epoch: 0 };
        let surface_id = SurfaceId::try_from(surface).map_err(|_| format!("shell surface '{surface}' exceeds the retained contract"))?;
        UiDocumentLease::try_publish(surface_id, identity, records).map_err(|error| semio_renderer_wgpu_program_bridge::retained_publication_refusal(surface, error))
    }

    /// 🎛️ React's Window Options fold state: `useState(true)` — the rail starts FOLDED and is opened
    /// by its own chip (`🖱️ui/🧱️elements/🪟️Window/🟦️.tsx:169-173`).
    pub fn measures_rail_folded(&self, window_id: &str) -> bool {
        self.measures_folded.get(window_id).copied().unwrap_or(true)
    }

    /// 📐️ The window’s resized Options pane hugs its measured content beneath the chip.
    pub fn window_measures_rect(&self, window_id: &str, body: Rect, theme: &Theme) -> Rect {
        let width = self.measures_width.get(window_id).copied().unwrap_or(theme.window_measures_default_width);
        let height = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_content_height(&window_measures_surface_id(window_id)).unwrap_or(body.h);
        PanelAnchor::TopRight.pane_body_rect(body, theme, width, height)
    }
}

//#endregion 📏️WindowMeasures
//#endregion ShellLifecycle

//#region ShellLifecycle
//#region 📏️WindowMeasures
pub fn measure_bindings(trigger: ui_contract::Trigger, action: &ActionDescriptor, extra: Option<(&str, DslValue)>) -> Result<ui_contract::UiNodeBindings, String> {
    let mut bindings = ui_contract::UiNodeBindings::default();
    bindings.try_push(measure_binding(trigger, action, extra)?).map_err(|_| "measure binding admits one action".to_string())?;
    Ok(bindings)
}

/// 🎯️ A measured row's click as its contract [`ui_contract::RowTarget`]: the descriptor's controller and version, its argument
/// map, and its action as the target's activation verb.
pub fn measure_row_target(action: &ActionDescriptor) -> Result<ui_contract::RowTarget, String> {
    let binding = measure_binding(ui_contract::Trigger::Activate, action, None)?;
    let args = match binding.args {
        Some(ui_contract::UiValue::Map(args)) => Some(args),
        None => None,
        Some(_) => return Err(format!("measure row action '{}' args are not an argument map", action.action)),
    };
    Ok(ui_contract::RowTarget { scope: binding.action.scope, version: binding.action.version, args, activation: Some(binding.action.name) })
}

/// 🔗️ A measure's `on_change` as the record's one binding: the authored args, plus `extra` merged over
/// them. The gesture's own scalar is merged over these again by the retained router.
pub fn measure_binding(trigger: ui_contract::Trigger, action: &ActionDescriptor, extra: Option<(&str, DslValue)>) -> Result<ui_contract::ActionBinding, String> {
    let mut entries = match action.args.as_ref() {
        Some(semio_framework_value::DslValue::Object(entries)) => entries.clone(),
        _ => Vec::new(),
    };
    if let Some((key, value)) = extra {
        entries.retain(|(existing, _)| existing != key);
        entries.push((key.to_string(), value));
    }
    let args = if entries.is_empty() {
        None
    } else {
        Some(serde_json::from_value::<ui_contract::UiValue>(dsl_value_as_json(&semio_framework_value::DslValue::Object(entries))).map_err(|error| format!("measure action '{}' args exceed the retained contract: {error}", action.action))?)
    };
    let action_id = ui_contract::ActionId::try_v1(&action.controller_id, &action.action).ok_or_else(|| format!("measure action '{}' exceeds the retained contract", action.action))?;
    Ok(ui_contract::ActionBinding { trigger, action: action_id, args, capability: None })
}

pub fn measure_activity(loading: Option<bool>, waiting: Option<bool>) -> ui_contract::Activity {
    match (loading, waiting) {
        (Some(true), _) => ui_contract::Activity::Loading,
        (_, Some(true)) => ui_contract::Activity::Waiting,
        _ => ui_contract::Activity::Idle,
    }
}

pub fn measure_slider(value: f64, min: f64, max: f64, step: Option<f64>, unit: Option<&str>) -> ui_contract::Component {
    ui_contract::Component::Slider(ui_contract::SliderProps { value, min, max, step: step.unwrap_or(0.0), unit: unit.map(UiText::clipped), ..Default::default() })
}

pub fn measure_container(role: ui_contract::ContainerRole, label: Option<&str>, default_open: Option<bool>) -> ui_contract::ContainerProps {
    ui_contract::ContainerProps { role, label: label.map(measure_label), description: None, required: None, error: None, default_open, drop_overlay: None }
}

pub fn measure_label(value: &str) -> ui_contract::Label {
    ui_contract::Label(UiText::clipped(value))
}

/// 🌿️ One labelled measure row with a distinct control child and retained disclosure state.
pub fn measure_tree_item(label: ui_contract::Label, default_open: Option<bool>) -> ui_contract::Component {
    ui_contract::Component::TreeItem(ui_contract::TreeItemProps {
        label,
        description: None,
        icon: None,
        default_open,
        draggable: None,
        drag_data: None,
        dimmed: None,
        selected: None,
        window: None,
        granularity: None,
        inline_toolbar: None,
        detail: None,
        row_actions: Default::default(),
        target: None,
    })
}
//#endregion 📏️WindowMeasures
//#endregion ShellLifecycle

//#region ShellLifecycle
//#region 🧭️PanelAnchorModel
impl PanelAnchor {
    /// 📐️ A pane fills toward the opposite chip row and shares its outer edge with its window.
    pub fn pane_body_rect(self, body: Rect, theme: &Theme, width: f32, height: f32) -> Rect {
        let width = width.clamp(0.0, body.w.max(0.0));
        let row = theme.control_height.min(body.h.max(0.0) * 0.5);
        let available = (body.h - 2.0 * row).max(0.0);
        let height = height.clamp(0.0, available);
        let x = match self.horizontal() {
            "left" => body.x,
            "right" => body.x + (body.w - width),
            _ => body.x + (body.w - width) * 0.5,
        };
        let y = body.y + row + match self.vertical() {
            "top" => 0.0,
            "bottom" => available - height,
            _ => (available - height) * 0.5,
        };
        Rect::new(x, y, width, height)
    }

    pub const ALL: [PanelAnchor; 8] = [PanelAnchor::TopLeft, PanelAnchor::TopMiddle, PanelAnchor::TopRight, PanelAnchor::RightMiddle, PanelAnchor::BottomRight, PanelAnchor::BottomMiddle, PanelAnchor::BottomLeft, PanelAnchor::LeftMiddle];

    pub fn as_str(&self) -> &'static str {
        match self {
            PanelAnchor::TopLeft => "top-left",
            PanelAnchor::TopMiddle => "top-middle",
            PanelAnchor::TopRight => "top-right",
            PanelAnchor::RightMiddle => "right-middle",
            PanelAnchor::BottomRight => "bottom-right",
            PanelAnchor::BottomMiddle => "bottom-middle",
            PanelAnchor::BottomLeft => "bottom-left",
            PanelAnchor::LeftMiddle => "left-middle",
        }
    }

    /// 🧭️ Parses one of the eight `ANCHORS` ids — the read side of every persisted dock document.
    pub fn from_str(value: &str) -> Option<PanelAnchor> {
        PanelAnchor::ALL.into_iter().find(|anchor| anchor.as_str() == value)
    }

    /// 🧭️ This anchor's slot in every `[_; 8]` the dock keys by anchor, in `ALL` order.
    pub fn index(&self) -> usize {
        match self {
            PanelAnchor::TopLeft => 0,
            PanelAnchor::TopMiddle => 1,
            PanelAnchor::TopRight => 2,
            PanelAnchor::RightMiddle => 3,
            PanelAnchor::BottomRight => 4,
            PanelAnchor::BottomMiddle => 5,
            PanelAnchor::BottomLeft => 6,
            PanelAnchor::LeftMiddle => 7,
        }
    }

    /// 🧭️ `"top"`/`"middle"`/`"bottom"` row of this anchor — the Rust twin of React's `anchorVertical`.
    pub fn vertical(&self) -> &'static str {
        match self {
            PanelAnchor::TopLeft | PanelAnchor::TopMiddle | PanelAnchor::TopRight => "top",
            PanelAnchor::BottomLeft | PanelAnchor::BottomMiddle | PanelAnchor::BottomRight => "bottom",
            PanelAnchor::LeftMiddle | PanelAnchor::RightMiddle => "middle",
        }
    }

    /// 🧭️ `"left"`/`"middle"`/`"right"` column of this anchor — the Rust twin of React's `anchorHorizontal`.
    pub fn horizontal(&self) -> &'static str {
        match self {
            PanelAnchor::TopLeft | PanelAnchor::BottomLeft | PanelAnchor::LeftMiddle => "left",
            PanelAnchor::TopRight | PanelAnchor::BottomRight | PanelAnchor::RightMiddle => "right",
            PanelAnchor::TopMiddle | PanelAnchor::BottomMiddle => "middle",
        }
    }

    /// 🧭️ Mirrors `PanelGroup::anchor()`'s corner mapping exactly; a group never maps to a middle anchor.
    /// 🧭️ This anchor as the shared `ui_contract::Anchor` vocabulary React's `flowFromAnchor` reads.
    /// `Left`/`Right` are the physical edges this target names its anchors by; `Start`/`End` are the
    /// logical ones the contract names them by, and in an LTR shell they coincide — which is exactly
    /// the mapping `🖼️Panel/🟦️.tsx`'s own `anchorHorizontal` makes.
    pub fn contract_anchor(&self) -> ui_contract::Anchor {
        match self {
            PanelAnchor::TopLeft => ui_contract::Anchor::TopStart,
            PanelAnchor::TopMiddle => ui_contract::Anchor::Top,
            PanelAnchor::TopRight => ui_contract::Anchor::TopEnd,
            PanelAnchor::RightMiddle => ui_contract::Anchor::End,
            PanelAnchor::BottomRight => ui_contract::Anchor::BottomEnd,
            PanelAnchor::BottomMiddle => ui_contract::Anchor::Bottom,
            PanelAnchor::BottomLeft => ui_contract::Anchor::BottomStart,
            PanelAnchor::LeftMiddle => ui_contract::Anchor::Start,
        }
    }

    /// 🧭️ The logical flow a panel docked here presents its content in — React's
    /// `flowFromAnchor(anchor)`, fed to the `FlowProvider` that wraps every `Panel`.
    pub fn flow(&self) -> ui_contract::UiFlow {
        ui_contract::UiFlow::for_anchor(self.contract_anchor())
    }

    pub fn from_group(group: PanelGroup) -> PanelAnchor {
        PanelAnchor::from_str(group.anchor()).unwrap_or(PanelAnchor::TopLeft)
    }
}

/// 🧭️ The framework's generic 8-anchor panel positioning model — mirrors `PanelGroup::anchor()`
/// (`🔨️modules/🛂️manifest/🦀️.rs`) and React's `Anchor`/`ANCHORS`
/// (`🔨️modules/🖱️ui/🎯️targets/⚛️react/🟦️.tsx`). Every anchor is an independent floating panel slot
/// carrying its own tab tree ({@link ShellDock}) and its own open/size/active-path chrome state
/// ({@link PanelAnchorState}) — the same `PanelDock`/`PanelState` pair React's `Layout` maps over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PanelAnchor {
    TopLeft,
    TopMiddle,
    TopRight,
    RightMiddle,
    BottomRight,
    BottomMiddle,
    BottomLeft,
    LeftMiddle,
}
//#endregion 🧭️PanelAnchorModel
//#endregion ShellLifecycle
