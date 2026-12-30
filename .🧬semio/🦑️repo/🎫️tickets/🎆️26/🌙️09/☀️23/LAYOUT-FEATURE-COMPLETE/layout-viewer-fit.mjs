/** 🖼️ Verifies the viewer's page fit against independent viewport arithmetic. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { fitCanvasFrame } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📷️framing/🟦️.ts";

const viewer = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer";
const preview = join(viewer, "🎭️modes/👁️view/🪟️windows/👁️preview");
const cases = JSON.parse(await readFile(join(preview, "🧪️tests/🔬️unit/viewer-fit.json"), "utf8"));
const source = await readFile(join(preview, "🦀️.rs"), "utf8");
const app = await readFile(join(viewer, "🦀️.rs"), "utf8");
const canvas = await readFile("🧰️framework/🔨️modules/🖱️ui/🎬️scene/📷️framing/🦀️.rs", "utf8");
const schema = JSON.parse(await readFile(join(preview, "🎚️config/🧬️schema/🔣️.json"), "utf8"));
const validate = new Ajv().compile(schema);
const authored = (name, text) => new RegExp("^(?:pub\\(crate\\) )?fn " + name + "\\b[\\s\\S]*?^\\}", "mu").exec(text)?.[0];
const projection = authored("camera_projection", source);
assert.ok(projection, "The preview should publish a viewport framing request before an explicit camera is stored");
assert.match(app, /input\.framing = framing;/u);
assert.match(app, /config\.camera = None;/u);
assert.match(app, /config\.camera = Some\(camera\.clone\(\)\);/u);
assert.equal(validate({ activePageId: "" }), true);
assert.equal(validate({ activePageId: "", camera: null }), false);
assert.equal(validate({ activePageId: "", camera: { x: 0, y: 0, zoom: 0 } }), false);
using db = new Database(":memory:");
const fit = db.query("SELECT ?1/2 AS x, ?2/2 AS y, max(0.05,min(32.0,max(?3-48.0,1.0)/?1,max(?4-48.0,1.0)/?2)) AS zoom");
for (const row of cases) {
  const size = row.pages[row.revision];
  const camera = size && fit.get(...size, ...row.viewport);
  assert.deepEqual(camera ? Object.values(camera) : row.camera ?? [0,0,1], row.fit, row.name);
  if (size) {
    const fitted = fitCanvasFrame({ revision: row.revision, bounds: [0, 0, ...size], padding: 24 }, ...row.viewport);
    assert.deepEqual(Object.values(fitted), row.fit, row.name + " renderer");
  }
  if (row.camera) {
    const [x,y,zoom] = row.camera;
    assert.equal(validate({ activePageId: row.page, camera: { x,y,zoom } }), true);
  }
}
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "viewer-fit-"));
try {
  const rust = join(folder, "check.rs"), bin = join(folder, process.platform === "win32" ? "check.exe" : "check");
  const point = n => Number.isInteger(n) ? n.toFixed(1) : String(n);
  const values = numbers => numbers.map(point).join(",");
  const camera = tuple => tuple ? "Some(LayoutCamera::from([" + values(tuple) + "]))" : "None";
  const core = canvas.slice(canvas.indexOf("pub struct Canvas2dFraming"), canvas.indexOf("#[cfg(test)]"));
  await writeFile(rust, [
    "extern crate self as semio_plugin;",
    "struct Page {id:String,width:f64,height:f64} struct LayoutSnapshot{pages:Vec<Page>}",
    "#[derive(Clone)] struct LayoutCamera{x:f64,y:f64,zoom:f64} impl Default for LayoutCamera{fn default()->Self{Self{x:0.,y:0.,zoom:1.}}} impl From<[f64;3]> for LayoutCamera{fn from([x,y,zoom]:[f64;3])->Self{Self{x,y,zoom}}}",
    "mod config{pub struct ViewerPageConfig{pub active_page_id:String,pub camera:Option<super::LayoutCamera>}}",
    core,
    authored("viewer_page_position", app),
    projection,
    "fn check(page:&str,sizes:&[(f64,f64)],manual:Option<LayoutCamera>,[w,h]:[f64;2],expected:[f64;3],revision:Option<u32>){let doc=LayoutSnapshot{pages:sizes.iter().enumerate().map(|(i,&(width,height))|Page{id:format!(\"sheet-{}\",i+1),width,height}).collect()}; let (pose,framing)=camera_projection(&doc,&config::ViewerPageConfig{active_page_id:page.to_owned(),camera:manual}); assert_eq!(framing.as_ref().map(|f|f.revision),revision); let actual=framing.and_then(|frame|frame.fit(w,h)).map_or([pose.x,pose.y,pose.zoom],|f|[f.x,f.y,f.zoom]); for (a,e) in actual.into_iter().zip(expected){assert!((a-e).abs()<1e-10,\"{a} != {e}\");}}",
    "fn main(){", ...cases.map(row => "check(" + JSON.stringify(row.page) + ",&[" + row.pages.map(size => "(" + values(size) + ")").join(",") + "]," + camera(row.camera) + ",[" + values(row.viewport) + "],[" + values(row.fit) + "]," + (row.revision === null ? "None" : "Some(" + row.revision + ")") + ");"), "}",
  ].join("\n"));
  const build = Bun.spawn(["rustc", "--edition=2024", "-A", "dead_code", rust, "-o", bin], { stderr: "pipe" });
  assert.equal(await build.exited, 0, await new Response(build.stderr).text());
  const run = Bun.spawn([bin], { stderr: "pipe" });
  assert.equal(await run.exited, 0, await new Response(run.stderr).text());
  console.log(JSON.stringify({ cases: cases.length, schema: true, retainedScene: true }));
} finally {
  await rm(folder, { recursive: true, force: true });
}
