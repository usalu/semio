import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { noLaneImageDetailV1 } from "../🟦️.ts";

test("a root inside a fixed funded compiler image says it cannot be regrown, with its size, in both languages", () => {
  const base = mkdtempSync(join(tmpdir(), "o26-fixed-image-"));
  try {
    const image = join(base, "p-16c1dec9"), root = join(image, "m", "u");
    mkdirSync(root, { recursive: true });
    writeFileSync(join(image, "image.json"), JSON.stringify({ version: 1, filesystemBytes: 12348030976 }));
    const detail = noLaneImageDetailV1(root);
    expect(detail).toContain("fixed funded child of 11776 MiB");
    expect(detail).toContain("festes finanziertes Kind-Image mit 11776 MiB");
    expect(detail).not.toBe("no lane image");
    expect(noLaneImageDetailV1(join(base, "other", "m", "u"))).toBe("no lane image / kein Lane-Image");
    writeFileSync(join(image, "image.json"), "{torn");
    expect(noLaneImageDetailV1(root)).toBe("no lane image / kein Lane-Image");
    writeFileSync(join(image, "image.json"), JSON.stringify({ filesystemBytes: -1 }));
    expect(noLaneImageDetailV1(root)).toBe("no lane image / kein Lane-Image");
  } finally { rmSync(base, { recursive: true, force: true }); }
});

test("growing a lane image without ports reports the fixed image instead of a bare refusal", () => {
  const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  expect(source).toContain("detail:noLaneImageDetailV1(root)");
  expect(source).not.toContain('detail:"no lane image"');
});
