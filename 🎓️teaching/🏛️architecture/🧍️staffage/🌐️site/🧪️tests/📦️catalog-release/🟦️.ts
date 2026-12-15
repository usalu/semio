/** 📦️ Validates the release boundary through the same plugin that loads every authored asset module; the oracle is ajv judging the same document against the schema of the catalog.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../../🎯️targets/⚛️react/🌐️vite/🟦️.ts — the plugin
 * @see https://ajv.js.org — ajv
 */
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import Ajv from "ajv";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { STAFFAGE_ASSET_QUERY, staffageAssetVitePlugin } from "../../../🎯️targets/⚛️react/🌐️vite/🟦️.ts";

const fixture = resolve(import.meta.dirname, "../../../🧫️fixtures/👤️sample-figure/🔣️.json");
const schema = resolve(import.meta.dirname, "../../../🧬️schema/🔣️.json");
const example = JSON.parse(readFileSync(fixture, "utf8")) as { asset: { dimensions: Record<string, number> } };

const noResolver = { resolve: async () => null };

async function load(file: string, release: boolean) {
  const plugin = staffageAssetVitePlugin(release);
  const module = await plugin.resolveId?.call(noResolver, file + STAFFAGE_ASSET_QUERY);
  if (typeof module !== "string") throw new Error("Expected an asset module for " + file);
  const loadAsset = plugin.load;
  return loadAsset?.(module);
}

async function withInvalidDocument<T>(use: (file: string) => Promise<T>): Promise<T> {
  const directory = mkdtempSync(join(tmpdir(), "staffage-release-"));
  const file = join(directory, "invalid.json");
  try {
    writeFileSync(file, JSON.stringify({ ...example, asset: { ...example.asset, dimensions: { ...example.asset.dimensions, heightM: 0 } } }));
    return await use(file);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

const verdictOfAjv = (document: unknown): { verdict: "valid" | "invalid" } => ({ verdict: new Ajv({ strict: false }).compile(JSON.parse(readFileSync(schema, "utf8")))(document) ? "valid" : "invalid" });

const invalidDocument = (): unknown => ({ ...example, asset: { ...example.asset, dimensions: { ...example.asset.dimensions, heightM: 0 } } });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "invalid-release": {
      subject: () => withInvalidDocument(async (file) => {
        await expect(load(file, true)).rejects.toThrow(/invalid\.json[\s\S]*dimension-invalid/u);
        return { projection: { verdict: "invalid" } };
      }),
      oracle: () => ({ projection: verdictOfAjv(invalidDocument()) }),
    },
    "invalid-development": {
      subject: () => withInvalidDocument(async (file) => {
        await expect(load(file, false)).resolves.toContain("dimension-invalid");
        return { projection: { verdict: "invalid" } };
      }),
      oracle: () => ({ projection: verdictOfAjv(invalidDocument()) }),
    },
    "valid-release": {
      subject: async () => {
        const source = await load(fixture, true);
        expect(source).toMatch(/"revision":"sha256:[0-9a-f]{64}"/u);
        expect(source).toContain('"issues":[]');
        return { projection: { verdict: "valid" } };
      },
      oracle: () => ({ projection: verdictOfAjv(example) }),
    },
  },
});
