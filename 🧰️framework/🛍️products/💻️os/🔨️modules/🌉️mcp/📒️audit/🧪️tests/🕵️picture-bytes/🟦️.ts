/** 🕵️ Third-party check of the shared audit fixture: `sharp` reads every replaced picture and `@noble/hashes` names it.
 * @see ./🦀️.rs */
import { describe, expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import sharp from "sharp";
import law from "../../🧫️fixtures/🔣️.json" with { type: "json" };

const bytesOf = (value: unknown): Buffer => (typeof value === "string" ? Buffer.from(value.slice(value.indexOf(",") + 1), "base64") : Buffer.from(value as number[]));

const replaced = (input: unknown, record: unknown, found: [Buffer, Record<string, unknown>][] = []): [Buffer, Record<string, unknown>][] => {
  if (typeof record !== "object" || record === null) return found;
  if ("omittedPicture" in record) found.push([bytesOf(input), (record as { omittedPicture: Record<string, unknown> }).omittedPicture]);
  else for (const [key, value] of Object.entries(record)) replaced((input as Record<string, unknown>)[key], value, found);
  return found;
};

describe("audit picture fixture", () => {
  test("every record names a picture sharp can read", async () => {
    const pictures = law.cases.flatMap((row) => ("redacted" in row ? replaced(row.input, row.redacted) : []));
    expect(pictures.length).toBe(3);
    for (const [bytes, record] of pictures) {
      expect(`image/${(await sharp(bytes).metadata()).format}`).toBe(record.mediaType as string);
      expect(Buffer.from(blake3(bytes)).toString("hex")).toBe(record.blake3 as string);
      expect(bytes.length).toBe(record.byteSize as number);
      expect(bytes.includes(law.marker)).toBe(true);
    }
  });

  test("a header followed by text is no picture", async () => {
    for (const name of ["a picture header followed by text stays", "a complete PNG frame whose pixel data is text stays"]) {
      const row = law.cases.find((row) => row.name === name)!;
      await expect(sharp(bytesOf((row.input as { payload: string }).payload)).raw().toBuffer()).rejects.toThrow();
    }
  });
});
