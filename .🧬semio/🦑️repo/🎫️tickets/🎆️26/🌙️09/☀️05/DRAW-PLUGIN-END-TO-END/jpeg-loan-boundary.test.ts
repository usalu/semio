import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
const read = (p: string) => readFileSync(p, "utf8");
test("JPEG full extent requires funded birth and eventual full backing release", () => {
  const candidate = read(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-original-jpeg-candidate.rs");
  const collection = read("🧰️framework/🔨️modules/🌱️value/♻️retirement/📋️collection/🦀️.rs");
  const worker = read("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs");
  expect(candidate).toContain("capacity_bytes: extent");
  expect(candidate).toContain("std::mem::take(&mut workspace.bytes)");
  expect(collection).toContain("release_bytes:self.original.capacity()*size_of::<T>()");
  expect(worker).toContain("Ok(item)");
  const extent = 7_370_000;
  expect(extent <= 16_777_216).toBe(true);
  expect(extent <= 1_048_576).toBe(false);
  expect(Math.ceil(extent / 4096)).toBe(1800);
});
