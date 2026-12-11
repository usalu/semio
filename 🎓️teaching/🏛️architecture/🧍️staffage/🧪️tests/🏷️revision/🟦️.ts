/** 🏷️ The browser-safe content revision agrees with @noble/hashes (the oracle), fast-json-stable-stringify and the shared vectors.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🔨️modules/🏷️revision/🟦️.ts
 * @see ../../🧫️fixtures/🏷️revision/🔣️.json
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import stringify from "fast-json-stable-stringify";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { canonicalJson, revisionOfText, sha256Hex } from "../../🔨️modules/🏷️revision/🟦️.ts";

const vectors = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../🧫️fixtures/🏷️revision/🔣️.json"), "utf8")) as {
  sha256: { text: string; hex: string }[];
  revision: { text: string; same: string }[];
  canonical: { value: unknown; text: string }[];
};
const encode = (value: string) => new TextEncoder().encode(value);
const reference = (bytes: Uint8Array): string => bytesToHex(sha256(bytes));
const LENGTHS = [0, 1, 54, 55, 56, 57, 63, 64, 65, 119, 120, 127, 128, 129, 1000, 65537];
const bytesOf = (length: number) => Uint8Array.from({ length }, (_, index) => (index * 131 + length) & 255);
const CATALOG_FILE = resolve(import.meta.dirname, "../../🗂️catalog/🌤️environments/🔣️.json");

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "published-vectors": {
      subject: () => {
        for (const vector of vectors.sha256) assert.equal(sha256Hex(encode(vector.text)), vector.hex);
        return { projection: vectors.sha256.map((vector) => ({ text: vector.text, hex: sha256Hex(encode(vector.text)) })) };
      },
      oracle: () => ({ projection: vectors.sha256.map((vector) => ({ text: vector.text, hex: reference(encode(vector.text)) })) }),
    },
    "block-borders": {
      subject: () => ({ projection: LENGTHS.map((length) => ({ length, hex: sha256Hex(bytesOf(length)) })) }),
      oracle: () => ({ projection: LENGTHS.map((length) => ({ length, hex: reference(bytesOf(length)) })) }),
    },
    "catalog-file": {
      subject: () => ({ projection: { hex: sha256Hex(readFileSync(CATALOG_FILE)) } }),
      oracle: () => ({ projection: { hex: reference(readFileSync(CATALOG_FILE)) } }),
    },
    "line-endings": {
      subject: () => ({
        projection: vectors.revision.map(({ text, same }) => {
          assert.equal(revisionOfText(text), revisionOfText(same));
          return { text, revision: revisionOfText(text), lfRevision: revisionOfText(same) };
        }),
      }),
      oracle: () => ({ projection: vectors.revision.map(({ text, same }) => ({ text, revision: `sha256:${reference(encode(same))}`, lfRevision: `sha256:${reference(encode(same))}` })) }),
    },
    "canonical-json": {
      subject: () => {
        for (const { value, text } of vectors.canonical) assert.equal(canonicalJson(value), text);
        return { projection: vectors.canonical.map(({ value }) => canonicalJson(value)) };
      },
      oracle: () => ({ projection: vectors.canonical.map(({ value }) => stringify(value)) }),
    },
  },
});
