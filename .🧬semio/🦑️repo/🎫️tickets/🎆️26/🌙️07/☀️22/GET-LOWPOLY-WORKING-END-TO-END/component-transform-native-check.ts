import { mkdir } from "node:fs/promises";
import { dirname, join } from "node:path";
import { dlopen, FFIType, suffix } from "bun:ffi";

const root = process.cwd();
const ticket = import.meta.dir;
const placementFile = "🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🗿️object/🦀️.rs";
const diffFile = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs";
const fixtureFile = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🧭️normal-channels/🌍️component-transform.json";
const baseline = process.argv.includes("--baseline");
const readSource = async (path: string) => {
  if (!baseline) return Bun.file(path).text();
  const result = Bun.spawnSync(["repo", "tools", "exec", "--light", "git", "--", "show", "HEAD:" + path], { cwd: root });
  if (result.exitCode !== 0) throw new Error(result.stderr.toString());
  return result.stdout.toString();
};
function block(source: string, marker: string) {
  const start = source.indexOf(marker);
  if (start < 0) throw new Error("Missing Rust item " + marker);
  let balance = 0;
  let opened = false;
  for (let cursor = start; cursor < source.length; cursor++) {
    if (source[cursor] === "{") { balance++; opened = true; }
    if (source[cursor] === "}") balance--;
    if (opened && balance === 0) return source.slice(start, cursor + 1);
  }
  throw new Error("Unterminated Rust item " + marker);
}
const [placement, motion, polygon, kernel, fixture] = await Promise.all([
  readSource(placementFile),
  readSource(diffFile),
  Bun.file("🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧱️polygon/🦀️.rs").text(),
  Bun.file("🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🫀️kernel/🦀️.rs").text(),
  Bun.file(fixtureFile).json(),
]);
const triple = (values: number[]) => "[" + values.map(value => String(value) + (Number.isInteger(value) ? ".0" : "")).join(", ") + "]";
const cases = fixture.cases.map((row: Record<string, any>) => {
  const transform = "LowpolyTransform { rotation: " + triple(row.rotation) + ", scale: " + triple(row.scale) + " }";
  const delta = row.kind === "rotate"
    ? "LowpolySelectionMotion::Turn { pivot: " + triple(fixture.pivot) + ", axis: " + triple(row.axis) + ", angle: " + row.angle + " }"
    : "LowpolySelectionMotion::Stretch { pivot: " + triple(fixture.pivot) + ", factor: " + triple(row.factor) + " }";
  return [
    "#[unsafe(no_mangle)] pub extern \"C\" fn " + row.kind + "_in_document_space() -> bool {",
    "let transform = " + transform + ";",
    "let motion = " + delta + ";",
    "let state = semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState { vertices: vec![Vertex { position: " + triple(fixture.base) + " }, Vertex { position: [1.0, 0.0, 0.0] }] };",
    "let moves = lowpoly_selection_moves(&state, &[0], &motion" + (baseline ? "" : ", &transform") + ").unwrap();",
    "let expected: [f32; 3] = " + triple(row.expected) + ";",
    "if moves.len() != 1 || moves[0].0 != 0 { return false; }",
    "if moves[0].1.into_iter().zip(expected).any(|(a, b)| (a - b).abs() >= 1e-5) { return false; }",
    baseline ? "" : "let d = motion.local_linear(&transform, false).unwrap(); let inv = motion.local_linear(&transform, true).unwrap(); for i in 0..3 { for j in 0..3 { let observed: f64 = (0..3).map(|k| d[i][k] * inv[k][j]).sum(); let expected = if i == j { 1.0 } else { 0.0 }; if (observed - expected).abs() >= 1e-10 { return false; } } }",
    "true }"
  ].join("\n");
}).join("\n");
const rust = [
  "#![allow(dead_code, unused_variables)]",
  "type Point = [f64; 3];",
  "mod polygon { use super::Point; " + block(polygon,"pub fn euler") + " }",
  block(polygon,"pub fn dot"),
  "#[derive(Clone, Copy)] enum MeshFault { InvalidParameter }",
  block(kernel,"pub fn finite"),
  "mod object { use super::*;",
  "#[derive(Clone, Copy)]",
  block(placement,"pub struct Placement"),
  block(placement,"impl Default for Placement"),
  "impl Placement {",
  block(placement,"fn matrix("),
  block(placement,"fn check("),
  baseline ? "" : block(placement,"pub fn document_linear_in_mesh"),
  "} } use object::Placement;",
  "struct LowpolyTransform { rotation: [f32; 3], scale: [f32; 3] }",
  "struct Vertex { position: [f32; 3] }",
  "mod semio_s_artifact_lowpoly_lowpoly_model { pub mod managed_mesh { pub struct LowpolyMeshState { pub(crate) vertices: Vec<crate::Vertex> } } }",
  "#[derive(Clone, Copy)]",
  block(motion,"pub enum LowpolySelectionMotion"),
  "impl LowpolySelectionMotion {",
  block(motion,"pub fn is_identity("),
  block(motion,"pub fn is_degenerate("),
  baseline ? block(motion,"pub fn position_of(") : block(motion,"fn local_linear("),
  "}",
  block(motion,"pub fn lowpoly_selection_moves("),
  cases,
].join("\n");

const output = join(ticket, "🗑️generated", "component-transform-native-" + (baseline ? "before" : "after") + "." + suffix);
await mkdir(dirname(output), { recursive: true });
const built = Bun.spawnSync(
  ["repo", "tools", "exec", "--light", "rustc", "--", "--crate-type=cdylib", "--edition=2024", "-o", output, "-"],
  { cwd: root, stdin: Buffer.from(rust), stdout: "inherit", stderr: "inherit" },
);
if (built.exitCode !== 0) process.exit(built.exitCode);
const compiled = dlopen(output, {
  rotate_in_document_space: { returns: FFIType.bool },
  scale_in_document_space: { returns: FFIType.bool },
});
const results = {
  rotation: compiled.symbols.rotate_in_document_space(),
  scale: compiled.symbols.scale_in_document_space(),
};
compiled.close();
console.log(JSON.stringify({ baseline, ...results }));
process.exit(Object.values(results).every(Boolean) ? 0 : 1);
