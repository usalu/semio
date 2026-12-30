import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync, mkdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import fixture from "./🔣️.json" with { type: "json" };
import { verifyNormsCanvasTreeBytesV1 } from "../🟦️.ts";

test("held Canvas bytes and inventory must match the retained source", async () => {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "norms-canvas-")), source = join(root, "cut"), product = join(root, "product"), db = new Database(":memory:");
  mkdirSync(source); mkdirSync(product);
  try {
    for (const row of fixture.cases) {
      writeFileSync(join(source, "source.json"), row.source);
      writeFileSync(join(product, "icon.json"), row.product);
      const trees = [{ root: product, destination: "canvas", owner: "canvas:runtime-assets", files: [{ name: "icon.json", source: "source.json" }] }];
      let checks = 0;
      const artifacts = [{ path: product, owner: row.owner, files: row.files, recheck: async () => { checks++; } }];
      const expected = db.query("select ?1=?2 and ?3='canvas:runtime-assets' and ?4='[\"icon.json\"]' accepted").get(row.source, row.product, row.owner, JSON.stringify(row.files)) as { accepted: number };
      expect(Boolean(expected.accepted), row.id).toBe(row.accepted);
      const run = verifyNormsCanvasTreeBytesV1(source, trees, artifacts as never, new AbortController().signal);
      if (row.accepted) { await expect(run).resolves.toBeUndefined(); expect(checks).toBe(2); }
      else await expect(run).rejects.toThrow();
    }
  } finally { db.close(); rmSync(root, { recursive: true, force: true }); }
});

test("refuses missing holders, escaping mappings, and cancellation", async () => {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "norms-canvas-")), product = join(root, "product");
  mkdirSync(product);
  try {
    const tree = { root: product, destination: "canvas", owner: "canvas:package-assets", files: [{ name: "x", source: "../outside" }] };
    const artifact = { path: product, owner: tree.owner, files: ["x"], recheck: async () => {} };
    await expect(verifyNormsCanvasTreeBytesV1(root, [tree], [], new AbortController().signal)).rejects.toThrow("Held Canvas artifact");
    await expect(verifyNormsCanvasTreeBytesV1(root, [tree], [artifact] as never, new AbortController().signal)).rejects.toThrow("mapping");
    const abort = new AbortController(); abort.abort(Error("cancelled"));
    await expect(verifyNormsCanvasTreeBytesV1(root, [tree], [artifact] as never, abort.signal)).rejects.toThrow("cancelled");
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("refuses symlink sources and duplicate held trees", async () => {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "norms-canvas-")), product = join(root, "product");
  mkdirSync(product);
  try {
    writeFileSync(join(product, "x"), "same");
    symlinkSync(join(product, "x"), join(root, "source"));
    const tree = { root: product, destination: "canvas", owner: "canvas:runtime-assets", files: [{ name: "x", source: "source" }] };
    const artifact = { path: product, owner: tree.owner, files: ["x"], recheck: async () => {} };
    await expect(verifyNormsCanvasTreeBytesV1(root, [tree], [artifact] as never, new AbortController().signal)).rejects.toThrow("physical Canvas file");
    await expect(verifyNormsCanvasTreeBytesV1(root, [tree, tree], [artifact] as never, new AbortController().signal)).rejects.toThrow("Distinct");
  } finally { rmSync(root, { recursive: true, force: true }); }
});
