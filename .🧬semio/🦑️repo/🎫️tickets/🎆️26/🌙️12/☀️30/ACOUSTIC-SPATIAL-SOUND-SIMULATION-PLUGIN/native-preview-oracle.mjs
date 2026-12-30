import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Vector3 } from "three";

const fixture = [
  { start: [2, 3, 1], end: [-2, 3, 1], width: 0.02 },
  { start: [2, 3, 1], end: [3, 4, 8], width: 0.05 },
  { start: [2, 3, 1], end: [2, 3, 3], width: 0.02 },
  { start: [1, 7, 0.2], end: [1.01, 0, 0.1], width: 0.01 },
];
const numbers = (values) => "[" + values.map((value) => Number.isInteger(value) ? value + ".0" : String(value)).join(", ") + "]";
const implementation = resolve("🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/📏️room-bounds.rs");
const cases = fixture.map(({ start, end, width }, i) => {
  const origin = new Vector3(...start);
  const target = new Vector3(...end);
  const centre = origin.clone().lerp(target, 0.5).toArray();
  const axis = target.clone().sub(origin).normalize().toArray();
  const scale = [origin.distanceTo(target), width, width];
  return `
#[test]
fn threejs_segment_${i}() {
    let path = bounds::segment_box(${numbers(start)}, ${numbers(end)}, ${width}).unwrap();
    let [x, y, z, w] = path.rotation;
    close(path.centre, ${numbers(centre)});
    close(path.scale, ${numbers(scale)});
    close([1.0 - 2.0 * (y*y + z*z), 2.0 * (x*y + w*z), 2.0 * (x*z - w*y)], ${numbers(axis)});
}`;
});
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "preview-oracle-"));
try {
  const source = join(folder, "preview-oracle.rs");
  const test = join(folder, process.platform === "win32" ? "preview-oracle.exe" : "preview-oracle");
  await writeFile(source, `#[path = ${JSON.stringify(implementation)}] mod bounds;
fn close(actual: [f64; 3], expected: [f64; 3]) {
    for (a, b) in actual.into_iter().zip(expected) { assert!((a-b).abs() < 1e-12, "{a} ≠ {b}"); }
}
${cases.join("\n")}`);
  const compiler = Bun.spawn(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "--test", source, "-o", test], { stdout: "inherit", stderr: "inherit" });
  if (await compiler.exited !== 0) throw new Error("Native preview fixture did not compile");
  const run = Bun.spawn([test], { stdout: "inherit", stderr: "inherit" });
  process.exitCode = await run.exited;
} finally {
  await rm(folder, { recursive: true, force: true });
}
