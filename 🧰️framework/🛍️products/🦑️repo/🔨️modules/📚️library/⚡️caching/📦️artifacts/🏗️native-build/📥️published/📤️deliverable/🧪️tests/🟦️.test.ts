/** 🧪️ The published Cargo deliverable copy: exact names, whole swap, no partial result.
 * @see ../🟦️.ts */
import { expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { copyPublishedCargoDeliverableV1 } from "../🟦️.ts";

function fixture(): { root: string; published: string; destination: string } {
  const root = mkdtempSync(join(tmpdir(), "cargo-deliverable-"));
  const published = join(root, "published");
  const destination = join(root, "dist", "build-dev");
  mkdirSync(published, { recursive: true });
  mkdirSync(destination, { recursive: true });
  return { root, published, destination };
}

test("published deliverable replaces the workspace deliverable whole and keeps the executable mode", () => {
  const { root, published, destination } = fixture();
  try {
    writeFileSync(join(destination, "stale"), "stale");
    writeFileSync(join(published, "tool"), "binary", { mode: 0o755 });
    writeFileSync(join(published, "tool.sources.json"), "{}");
    writeFileSync(join(published, ".semio-artifact.json"), "{}");
    copyPublishedCargoDeliverableV1(published, destination, ["tool", "tool.sources.json"]);
    expect(readdirSync(destination).sort()).toEqual(["tool", "tool.sources.json"]);
    expect(readFileSync(join(destination, "tool"), "utf8")).toBe("binary");
    expect(statSync(join(destination, "tool")).mode & 0o111).not.toBe(0);
    expect(readdirSync(join(root, "dist"))).toEqual(["build-dev"]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a published deliverable lacking a name leaves the workspace deliverable untouched", () => {
  const { root, published, destination } = fixture();
  try {
    writeFileSync(join(destination, "kept"), "kept");
    writeFileSync(join(published, "tool"), "binary");
    expect(() => copyPublishedCargoDeliverableV1(published, destination, ["tool", "tool.sources.json"])).toThrow("tool.sources.json");
    expect(readdirSync(destination)).toEqual(["kept"]);
    expect(readdirSync(join(root, "dist"))).toEqual(["build-dev"]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
