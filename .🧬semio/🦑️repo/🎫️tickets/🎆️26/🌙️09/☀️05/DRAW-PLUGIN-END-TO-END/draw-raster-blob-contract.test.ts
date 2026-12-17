import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";

const workspace = new URL("../../../../../../../", import.meta.url);
const owner = new URL("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️raster-blob/", workspace);
const { parseDrawingRasterBlobReference } = await import(new URL("🟦️.ts", owner).href);
const schema = await Bun.file(new URL("🔣️.json", owner)).json();
const validate = new Ajv2020({ strict: true }).compile(schema);

test("Draw SPB1 references agree with the independent schema and exact RGBA byte count", () => {
  const blob = { version: 1, root: "0123".repeat(16), size: 131072, pages: 3 };
  const manifest = { width: 256, height: 128, format: "rgba8", blob };
  const rows = [
    [manifest, true],
    [{ ...manifest, width: 0 }, false],
    [{ ...manifest, width: Number.MAX_SAFE_INTEGER }, false],
    [{ ...manifest, height: 129 }, false],
    [{ ...manifest, format: "rgb8" }, false],
    [{ ...manifest, samples: [] }, false],
    [{ ...manifest, blob: { ...blob, size: 131071 } }, false],
    [{ ...manifest, blob: { ...blob, pages: 2 } }, false],
    [{ ...manifest, blob: { ...blob, root: "A".repeat(64) } }, false],
    [{ ...manifest, blob: { ...blob, root: new String(blob.root) } }, false],
    [{ ...manifest, blob: { ...blob, extension: 1 } }, false],
    [{ ...manifest, width: 8192, height: 8192, blob: { ...blob, size: 268435456, pages: 4100 } }, true],
  ] as const;
  for (const [value, accepted] of rows) {
    const oracle = Boolean(validate(value) && 4n * BigInt(value.width) * BigInt(value.height) === BigInt(value.blob.size)
      && (BigInt(value.blob.size) + 65479n) / 65480n === BigInt(value.blob.pages));
    expect(oracle).toBe(accepted);
    if (accepted) expect(parseDrawingRasterBlobReference(value)).toEqual(value);
    else expect(() => parseDrawingRasterBlobReference(value)).toThrow();
  }
});
