/** 🔍️ Threads Draw's committed pane measurements into mounted snapshot preparation. */
import { readFileSync, writeFileSync } from "node:fs";
const draw = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any";
const ticket = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END";
const editor = draw + "/✏️editor/🖥️play-app/🦀️.rs";
const roots = ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin", "✏️s/🔌️plugins/📏️layout", "✏️s/🔌️plugins/🏗️fem", "✏️s/🔌️plugins/🖍️draw"];
const edits = new Map();
let declarations = 0, calls = 0;
for (const root of roots) {
  for (const relative of new Bun.Glob("**/*.rs").scanSync({cwd: root})) {
    const path = root + "/" + relative;
    const before = readFileSync(path, "utf8");
    if (!before.includes("mounted_job_prepare_snapshot_read")) continue;
    const after = before.split("\n").map(line => {
      if (line.includes("fn mounted_job_prepare_snapshot_read(")) {
        if (line.includes("window_transients")) throw Error("Viewport seam already exists in " + path);
        const type = root.startsWith("✏️s") ? "semio_plugin::WindowTransientOwnerRegistry"
          : path.includes("bounded-viewer-fixture-and-viewer-laws") ? "semio_plugin_window_transient::window_transient::WindowTransientOwnerRegistry"
          : "WindowTransientOwnerRegistry";
        const forwards = path.includes("/📖️viewer-app/") || path.includes("/🖊️editor-app/") || path.includes("bounded-viewer-fixture-and-viewer-laws");
        const parameter = forwards || path === editor ? "window_transients" : "_window_transients";
        const declaration = line.replace(/(&[\w:]*WindowConfigOwnerRegistry),/, "$1, " + parameter + ": &" + type + ",");
        if (declaration === line) throw Error("Unrecognized preparation declaration in " + path);
        declarations++;
        return declaration;
      }
      if (!line.includes("::mounted_job_prepare_snapshot_read(")) return line;
      const call = line
        .replace("snapshot, windows, view, grant", "snapshot, windows, window_transients, view, grant")
        .replace(/(&self\.stores\.window_config_store),(\s*)(?=view|Some\(view_state\))/, "$1,$2&self.stores.window_transient_store,$2");
      if (call === line) throw Error("Unrecognized preparation caller in " + path);
      calls++;
      return call;
    }).join("\n");
    if (after !== before) edits.set(path, {before, after});
  }
}
if (declarations !== 14 || calls !== 5) throw Error("Expected fourteen declarations and five callers, found " + declarations + " and " + calls);
function replace(path, needle, replacement) {
  const update = edits.get(path) ?? (() => { const before = readFileSync(path, "utf8"); return {before, after: before}; })();
  if (update.after.split(needle).length !== 2) throw Error("Source changed in " + path + ": " + needle);
  update.after = update.after.replace(needle, replacement);
  edits.set(path, update);
}
replace(editor, `        let zoom = view.into_iter().flat_map(|view| &view.window_instances)
            .filter(|window| window.window_kind_id == DRAWING_PLAY_WINDOW_CANVAS)
            .filter_map(|window| {
                let owner = windows.borrow(DRAWING_PLAY_WINDOW_CANVAS, &window.id)?;
                Some(owner.get::<canvas_window::config::DrawingCanvasWindowConfigOwner>()?.viewport.zoom)
            })
            .filter(|zoom| zoom.is_finite() && *zoom > 0.0)
            .reduce(f64::max);
        let side = zoom.and_then(|zoom| mounted::with_visual(Some(operation), |scene, _, fresh| {
            if fresh { scene.map(|scene| raster_quality::raster_side(&scene.plan, zoom)) } else { None }`,
`        let physical_zoom = view.into_iter().flat_map(|view| &view.window_instances)
            .filter(|window| window.window_kind_id == DRAWING_PLAY_WINDOW_CANVAS)
            .filter_map(|window| {
                let owner = windows.borrow(DRAWING_PLAY_WINDOW_CANVAS, &window.id)?;
                let zoom = owner.get::<canvas_window::config::DrawingCanvasWindowConfigOwner>()?.viewport.zoom;
                let dpr = window_transients
                    .borrow_committed::<canvas_window::transient::DrawingCanvasWindowTransientOwner>(&window.id, window_transients.document_generation())
                    .and_then(|(_, state)| state.viewport_measurement)
                    .map(|measurement| measurement.dpr);
                raster_quality::physical_zoom(zoom, dpr)
            })
            .reduce(f64::max);
        let side = physical_zoom.and_then(|zoom| mounted::with_visual(Some(operation), |scene, _, fresh| {
            if fresh { scene.map(|scene| raster_quality::raster_side(&scene.plan, zoom)) } else { None }`);
const quality = draw + "/✏️editor/🖥️play-app/🔍️raster-quality/🦀️.rs";
replace(quality, "fn image_needs_detail(", `/// 📏️ Converts committed CSS zoom to projected device pixels per drawing unit.
pub(super) fn physical_zoom(zoom: f64, dpr: Option<f64>) -> Option<f64> {
    let dpr = dpr.unwrap_or(1.0);
    let density = zoom * dpr;
    (zoom > 0.0 && dpr > 0.0 && density.is_finite() && density > 0.0).then_some(density)
}

fn image_needs_detail(`);
replace(quality, "        zoom: f64,\n        expected: u32,", "        zoom: f64,\n        dpr: Option<f64>,\n        expected: u32,");
replace(quality, "            let side = if image_needs_detail(row.zoom, row.source, row.samples, row.crop, row.extent, transform) {",
  "            let side = if physical_zoom(row.zoom, row.dpr).is_some_and(|zoom|\n                image_needs_detail(zoom, row.source, row.samples, row.crop, row.extent, transform)) {");
replace(ticket + "/draw-raster-density-oracle-dec30.mjs", "side => side * row.zoom", "side => side * row.zoom * (row.dpr ?? 1)");
replace(ticket + "/draw-raster-density-native-proof-dec30.mjs", "floats([row.zoom])", "floats([row.zoom * (row.dpr ?? 1)])");
for (const [path, {before}] of edits) if (readFileSync(path, "utf8") !== before) throw Error("Concurrent change in " + path);
for (const [path, {after}] of edits) writeFileSync(path, after);
console.log(JSON.stringify({declarations, calls, edited: [...edits.keys()]}));
