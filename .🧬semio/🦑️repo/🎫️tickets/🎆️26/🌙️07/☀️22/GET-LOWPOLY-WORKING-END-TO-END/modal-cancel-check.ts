/** 🖱️ Runs the authored modal pointer cancellation cases against the exact Rust value methods and a Three.js dot product. */
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { Vector3 } from "three";

const owner = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🎛️operation/";
const source = await Bun.file(join(owner, "🦀️.rs")).text();
const start = source.indexOf("/// 📏️ The one adjustable");
const end = source.indexOf("    fn to_value(&self)");
assert(start >= 0 && end > start);
const rows = (await Bun.file(join(owner, "🧪️tests/🧫️fixtures/🔣️.json")).json()).cancelDrag;
type Point = [number, number, number];
const cases = rows.map((row: { kind: string; start: number; moved: number; anchor: Point; pointer: Point }) => {
  const displacement = new Vector3(...row.pointer).sub(new Vector3(...row.anchor));
  assert.equal(row.start + displacement.dot(new Vector3(1, 0, 1)), row.moved);
  const number = (value: number) => value.toFixed(5);
  const array = (values: number[]) => "[" + values.map(number).join(", ") + "]";
  return `(${JSON.stringify(row.kind)}, ${number(row.start)}, ${number(row.moved)}, ${array(row.anchor)}, ${array(row.pointer)})`;
});
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const rust = join(generated, "modal-cancel.rs");
const binary = join(generated, process.platform === "win32" ? "modal-cancel.exe" : "modal-cancel");
await Bun.write(rust, source.slice(start, end) + `
}
#[test]
fn neutral_cancellation_cases() {
    for (kind, initial, changed, anchor, cursor) in [${cases.join(",\n")}] {
        let open = LowpolyOperation::new(OperationKind::from_id(kind).unwrap(), "obj".into(), &[4, 7]).with_value(initial);
        let moved = open.clone().pressed(anchor).dragged(cursor, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.01, false, false);
        assert_eq!(moved.value, changed);
        let restored = moved.cancel_drag().expect("active drag");
        assert_eq!(restored, open);
        assert!(restored.cancel_drag().is_none());
    }
}
`);
const linked = Bun.spawnSync(["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc", "--edition=2021", "--test", rust, "-o", binary], { stdout: "inherit", stderr: "inherit" });
if (!linked.success) process.exit(linked.exitCode ?? 1);
const result = Bun.spawnSync(["repo", "tools", "exec", "--light", "bun", "--", "-e", "const test = Bun.spawnSync([" + JSON.stringify(binary) + "], { stdout: 'inherit', stderr: 'inherit' }); process.exit(test.exitCode ?? 1);"], { stdout: "inherit", stderr: "inherit" });
process.exit(result.exitCode ?? 1);
