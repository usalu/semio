import { test, expect } from "bun:test";
import { mkdtemp, mkdir, writeFile, rm, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import fixture from "./cas-reader-cases.json" with { type: "json" };

const reader = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗜️packed/🎓️reader/🟦️.ts");
const layout = JSON.parse(await readFile(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json"), "utf8"));
const { casReaderReadsPackedV1 } = await import(pathToFileURL(reader).href);
const schema = { type: "object", required: ["version", "formats"], properties: { version: { const: 1 }, formats: { type: "array", items: { type: "string" }, contains: { const: "packed" } } } };
const accepted = new Ajv().compile(schema);

test("recovered reader honors installed generation declarations on Unix and Windows layouts", async () => {
  const generated = join(import.meta.dir, "🗑️generated"); await mkdir(generated, { recursive: true });
  const home = await mkdtemp(join(generated, "cas-"));
  try {
    for (const platform of ["darwin", "win32"] as const) {
      const local = join(home, "local");
      const root = platform === "win32" ? join(local, ...layout.windowsDirectory) : join(home, ...layout.unixReceiptDirectory);
      const env = { SEMIO_REPO_INSTALL_HOME: home, LOCALAPPDATA: local };
      for (const row of fixture.cases) {
        await rm(root, { recursive: true, force: true });
        await mkdir(join(root, "g", fixture.generation), { recursive: true });
        if (row.current) await writeFile(join(root, "current.json"), JSON.stringify(row.current));
        if (row.formats) await writeFile(join(root, "g", fixture.generation, "store-formats.json"), JSON.stringify(row.formats));
        const validGeneration = row.current?.generation === fixture.generation;
        expect(Boolean(validGeneration && row.formats && accepted(row.formats))).toBe(row.expected);
        expect(casReaderReadsPackedV1(env, platform)).toBe(row.expected);
      }
      await writeFile(join(root, "current.json"), "{");
      expect(casReaderReadsPackedV1(env, platform)).toBe(false);
    }
  } finally { await rm(home, { recursive: true, force: true }); }
});
