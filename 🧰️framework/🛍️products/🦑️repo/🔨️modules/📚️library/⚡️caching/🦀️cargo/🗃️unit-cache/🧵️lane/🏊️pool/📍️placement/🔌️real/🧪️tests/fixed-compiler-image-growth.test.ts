import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { growLaneImageV1 } from "../🟦️.ts";

test("a lane refused growth inside a fixed compiler image names that image and its size", async () => {
  const image = mkdtempSync(join(tmpdir(), "fixed-image-"));
  try {
    const cache = join(image, "m", "u");
    mkdirSync(cache, { recursive: true });
    writeFileSync(join(image, "image.json"), JSON.stringify({ filesystemBytes: 11775 * 1024 ** 2 }));
    const made = await growLaneImageV1(cache, "p1", 1);
    expect(made.grown).toBe(false);
    expect(made.detail).toContain("fixed funded child of 11775 MiB");
  } finally { rmSync(image, { recursive: true, force: true }); }
});
