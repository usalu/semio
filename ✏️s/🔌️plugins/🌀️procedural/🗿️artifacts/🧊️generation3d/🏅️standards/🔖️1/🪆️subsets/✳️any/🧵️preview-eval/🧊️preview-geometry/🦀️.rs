//! 🧊️ Generation3d's graph addresses, hover groups and mark targets over the domain-neutral preview geometry of [`semio_os_flow_preview`]. See [`super`].

use std::collections::BTreeMap;

pub use semio_os_flow_preview::{
    apply_show_mode_mesh, build_preview_mesh_table, decode_preview_mesh_pack, echoed_fault, geometry_extension_address, inline_preview_mesh, is_brep_geometry_handle, mesh_has_preview_geometry, pending_preview_handles, point_marker_mesh,
    preview_channel_items_for_widget, preview_fit_json, preview_fit_revision, preview_history_handle, preview_mesh_role, preview_retention_handles, preview_tessellate_requests, preview_tessellation_count, preview_tolerance,
    preview_viewport_items_for_widget, retain_preview_meshes, session_preview_mesh, vector_marker_mesh, FlowTessellateResolve, MeshResolution, PreviewBounds, PreviewChannelItem, PreviewEvaluationSource, PreviewInlineGeometry, PreviewMeshBounds,
    PreviewMeshIds, PreviewMeshLookup, PreviewMeshPlacement, PreviewMeshTable, PreviewScopeCopy, PreviewTessellateReceive, PREVIEW_FIT_PADDING, PREVIEW_GEOMETRY_EXTENSION_ID, PREVIEW_MESH_ROLES,
};

//#region 🧊️Geometry
/// 🗺️ A world instance and its two ancestors in the graph mark domain.
pub struct PreviewChannelAddress<'a> {
    pub widget: &'a str,
    pub port: String,
    pub instance: String,
    input: bool,
    channel: &'a str,
}

impl<'a> PreviewChannelAddress<'a> {
    /// 🧭️ Constructs the stable world address for one output or input instance.
    pub fn new(widget: &'a str, channel: &'a str, index: usize, input: bool) -> Self {
        let port = semio_s_artifact_procedural_3d_model::graph_port_id(widget, channel, input);
        let instance = semio_s_artifact_procedural_3d_model::graph_instance_id(widget, channel, input, index);
        Self { widget, port, instance, input, channel }
    }

    /// 🏷️ Makes the input direction visible in the world instance label.
    pub fn label(&self) -> String {
        let arrow = if self.input { "← " } else { "" };
        format!("{arrow}{}@{}", self.widget, self.channel)
    }

    /// 🎯️ Accepts a graph mark on the instance's port or widget.
    pub fn marked(&self, targets: &crate::PreviewGraphTargets<'_>) -> bool {
        targets.marks(self.widget, &self.port)
    }

    /// 🔌️ Gives this instance the interaction ID of its directional port.
    pub fn interaction_id(&self) -> String {
        semio_s_artifact_procedural_3d_model::GraphTargetKind::Handle.target(&self.port)
    }
}

/// 🪪️ Addresses one previewed item in the graph mark domain.
pub trait PreviewItemAddress {
    /// 🪪️ Keeps visual instances distinct by direction under the graph's shared port target.
    fn address<'a>(&'a self, widget: &'a str) -> PreviewChannelAddress<'a>;
}

impl PreviewItemAddress for PreviewChannelItem<'_> {
    fn address<'a>(&'a self, widget: &'a str) -> PreviewChannelAddress<'a> {
        PreviewChannelAddress::new(widget, &self.channel, self.index, self.is_input())
    }
}

/// 📚️ The exact directional targets behind hover references carried by one viewport publication.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PreviewHoverGroups(BTreeMap<String, Vec<String>>);

impl PreviewHoverGroups {
    /// 🎯️ Resolves one viewport reference against the publication that produced it.
    pub fn targets(&self, id: &str) -> Option<&[String]> {
        self.0.get(id).map(Vec::as_slice)
    }
}

/// 🪟️ Keeps the current exact viewport publications owned by one artifact instance.
#[derive(Default)]
pub struct PreviewHoverPublications {
    windows: BTreeMap<String, PreviewHoverGroups>,
}

impl PreviewHoverPublications {
    /// 📌️ Replaces the viewport publication after assembly succeeds.
    pub fn publish(&mut self, window: &str, groups: PreviewHoverGroups) {
        if groups.0.is_empty() { self.windows.remove(window); }
        else { self.windows.insert(window.to_owned(), groups); }
    }

    /// 🧹️ Releases the publications of windows that are no longer mounted.
    pub fn retain_windows(&mut self, mut mounted: impl FnMut(&str) -> bool) {
        self.windows.retain(|window, _| mounted(window));
    }

    /// 🔐️ Resolves only references published by the window that sent the pointer action.
    pub fn targets(&self, window: &str, reference: &str) -> Option<&[String]> {
        self.windows.get(window)?.targets(reference)
    }
}

/// 🎯️ Publishes every distinct port with the same pick geometry at the preview's common identity pose.
pub fn attach_preview_hover_targets(
    instances: &mut [semio_framework_pack_json::Value],
    granularity: &str,
    aliases: &std::collections::HashMap<String, String>,
    revision: u64,
) -> PreviewHoverGroups {
    use semio_framework_pack_json::{Object, Value, to_string};
    use std::collections::{BTreeMap, BTreeSet};

    let mut ports_by_mesh = BTreeMap::<&str, BTreeSet<&str>>::new();
    for instance in instances.iter() {
        if let (Some(mesh), Some(port)) = (
            instance.get("meshId").and_then(Value::as_str),
            instance.get("interactionId").and_then(Value::as_str),
        ) {
            let geometry = aliases.get(mesh).map_or(mesh, String::as_str);
            ports_by_mesh.entry(geometry).or_default().insert(port);
        }
    }
    let mut referenced = BTreeMap::new();
    let groups: BTreeMap<_, _> = ports_by_mesh.into_iter().enumerate().filter_map(|(index, (mesh, ports))| {
        if ports.len() < 2 || ports.iter().any(|port| port.is_empty() || port.len() > 256) { return None; }
        let target = |granularity: &str, id: String| {
            let mut target = Object::new();
            target.insert("granularity", Value::String(granularity.to_owned()));
            target.insert("id", Value::String(id));
            Value::Object(target)
        };
        let targets = Value::Array(ports.iter().map(|port| target(granularity, (*port).to_owned())).collect());
        if to_string(&targets).len() <= 4096 { return Some((mesh.to_owned(), targets)); }
        let id = format!("preview-hover:{revision}:{index}");
        referenced.insert(id.clone(), ports.into_iter().map(str::to_owned).collect());
        Some((mesh.to_owned(), Value::Array(vec![target(semio_plugin::INTERACTION_HOVER_GROUP_GRANULARITY, id)])))
    }).collect();
    if groups.is_empty() { return PreviewHoverGroups::default(); }
    for instance in instances {
        let Some(mesh) = instance.get("meshId").and_then(Value::as_str) else { continue; };
        let geometry = aliases.get(mesh).map_or(mesh, String::as_str);
        let Some(targets) = groups.get(geometry) else { continue; };
        if let Some(object) = instance.as_object_mut() { object.insert("hoverTargets", targets.clone()); }
    }
    PreviewHoverGroups(referenced)
}

/// 🪪️ Preview-enabled widgets and typed channel relays in declaration order.
pub fn preview_widget_ids(host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot) -> Vec<String> {
    use semio_framework_artifact_flow_flow::Widget;
    use semio_s_artifact_procedural_3d_model::{widget_id, widget_previews};
    host_snapshot.widgets.iter().filter(|widget| {
        widget_previews(widget) || matches!(widget, Widget::Variable { .. })
    }).map(|widget| widget_id(widget).to_owned()).collect()
}


/// 🎯️ Raw IDs decoded once for matching surface geometry and authored wires.
#[derive(Default)]
pub struct PreviewGraphTargets<'a> {
    nodes: std::collections::BTreeSet<&'a str>,
    handles: std::collections::BTreeSet<&'a str>,
    edges: std::collections::BTreeSet<&'a str>,
}

impl<'a> PreviewGraphTargets<'a> {
    pub fn from_ids(ids: impl IntoIterator<Item = &'a String>) -> Self {
        use semio_s_artifact_procedural_3d_model::GraphTargetKind::{self, Edge, Handle, Node};
        let mut targets = Self::default();
        for id in ids {
            if let Some((kind, id)) = GraphTargetKind::parse(id) {
                match kind { Node => &mut targets.nodes, Handle => &mut targets.handles, Edge => &mut targets.edges }.insert(id);
            }
        }
        targets
    }

    pub fn marks(&self, widget: &str, port: &str) -> bool {
        self.nodes.contains(widget) || self.handles.contains(port)
    }
}

/// 🔌️ Geometry endpoints reached through a hovered wire or inlet.
#[derive(Default)]
pub struct PreviewWireHover<'a> {
    pub ports: std::collections::BTreeSet<String>,
    pub input_widgets: std::collections::BTreeSet<&'a str>,
    pub output_widgets: std::collections::BTreeSet<&'a str>,
}

impl<'a> PreviewWireHover<'a> {
    fn include_endpoint(&mut self, widget: &'a str, channel: &str, input: bool) {
        if channel.is_empty() {
            let widgets = if input { &mut self.input_widgets } else { &mut self.output_widgets };
            widgets.insert(widget);
        } else {
            self.ports.insert(semio_s_artifact_procedural_3d_model::graph_port_id(widget, channel, input));
        }
    }

    /// 🎯️ Checks the precise endpoint or a whole-dictionary endpoint on its own side.
    pub fn matches(&self, widget: &str, port: &str, input: bool) -> bool {
        let widgets = if input { &self.input_widgets } else { &self.output_widgets };
        widgets.contains(widget) || self.ports.contains(port)
    }
}

/// 🔗️ Projects hovered wires to both endpoints and hovered inlets to their producers.
pub fn preview_wire_hover<'a>(
    host: &'a semio_framework_artifact_flow_flow::FlowHostSnapshot,
    hovered: &PreviewGraphTargets<'_>,
) -> PreviewWireHover<'a> {
    let mut endpoints = PreviewWireHover::default();
    if hovered.edges.is_empty() && hovered.handles.is_empty() {
        return endpoints;
    }
    for wire in &host.synapses {
        if hovered.edges.contains(wire.id.as_str()) {
            endpoints.include_endpoint(&wire.from, &wire.from_port, false);
            endpoints.include_endpoint(&wire.to, &wire.to_port, true);
        } else if hovered.handles.contains(semio_s_artifact_procedural_3d_model::graph_port_id(&wire.to, &wire.to_port, true).as_str()) {
            endpoints.include_endpoint(&wire.from, &wire.from_port, false);
        }
    }
    endpoints
}
