import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateSync } from "node:zlib";
import { describe, expect, it } from "bun:test";
import { id, label } from "../../🟦️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const assets = join(here, "../../../../🖼️assets/🌅️sunset");
const carrier = () => readFileSync(join(assets, "🗣️.dsl.semio"), "utf8");
const images = () => readdirSync(assets).filter((name) => name.endsWith(".png"));
const content = (path: string) => {
  const data = readFileSync(path);
  return path.endsWith(".png") ? Buffer.concat([data.subarray(16, 24), inflateSync(data.subarray(41, 41 + data.readUInt32BE(33)))]) : data;
};

describe("sunset", () => {
  it("is what its generator writes", () => {
    const written = mkdtempSync(join(tmpdir(), "raster-sunset-"));
    try {
      const run = spawnSync(process.platform === "win32" ? "python" : "python3", ["-I", join(here, "../../🐍️.py"), join(here, "../../../../../../../../../../../../.."), written], { encoding: "utf8" });
      expect(run.status, run.stderr).toBe(0);
      expect(readdirSync(written).sort()).toEqual(readdirSync(assets).sort());
      for (const name of readdirSync(assets)) expect(content(join(written, name)).equals(content(join(assets, name))), name).toBe(true);
    } finally {
      rmSync(written, { recursive: true, force: true });
    }
  });

  it("stays small and keeps every image within one synced change", () => {
    expect(label).toEqual({ en: "Sunset", de: "Abendrot" });
    expect(carrier()).toContain(`id=semio-${id}`);
    let bytes = carrier().length;
    for (const name of images()) {
      const image = readFileSync(join(assets, name));
      expect(image.readUInt32BE(16) * image.readUInt32BE(20), name).toBeLessThanOrEqual(64_512);
      bytes += image.length;
    }
    expect(bytes).toBeLessThan(64 * 1024);
  });

  it("shows shapes, text, a group, a mask, blend modes and an adjustment", () => {
    const text = carrier();
    for (const part of ["kind=group", "kind=adjustment", "adjustment=hueSaturation", "mask {", "blend=screen", "blend=multiply", "blend=softLight", "ellipse ", "rounded-rectangle ", "text text="]) expect(text).toContain(part);
    for (const name of images()) expect(text).toContain(`key=${name.replace("🖼️", "").replace(".png", "")} `);
  });
});
