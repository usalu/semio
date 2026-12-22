/// 🔭️ Kind infos and test fixture hosts: the port side law, the kind infos JSON, the fixture and bridge hosts and the slider track point.

/// 🧪️ Installs first-party light (+brep) flow extension manifests and real in-process ops for fixture tests.


/// 🌿️ All 9 first-party flow extensions install into the shared registry and each contributes
/// at least one evaluable neuron kind — procedural3d's flow graph can reach every extension.
/// 🔌️ The catalogue-wide port-side law: one operator's INPUT ids and OUTPUT ids are disjoint,
/// because `"{nodeId}@{portId}"` is the only public name a wire endpoint has. Driven over the LIVE
/// first-party catalogue — every operator every shipped extension registers — so a new operator
/// cannot reintroduce the ambiguity that made a press on `extrusion-axis`'s output `z` begin a wire
/// from its INPUT `z`. Ticket 26/09/09/PROCEDURAL-3D-END-TO-END.
///
/// @see `✏️s/🧑‍💻dev/🌊️flow/🧫️fixtures/🔌️port-sides/🔣️.json`







include!("📦️host-support.rs");
fn widget_slider_track_screen_point(host: &FlowHost, widget_id: &str) -> (f64, f64) {
    let node = host.dag.graph.host_snapshot.nodes.iter().find(|n| n.id == widget_id).expect("node");
    let (wx, wy) = dag::slider_track_center(node).expect("slider track");
    let cam = Camera { x: host.host_snapshot.camera.x, y: host.host_snapshot.camera.y, zoom: host.host_snapshot.camera.zoom };
    let viewport = Viewport { width: host.viewport_w, height: host.viewport_h, dpr: host.viewport_dpr };
    let screen = world_to_screen(&cam, &viewport, Point::new(wx, wy));
    (screen.x, screen.y)
}
