import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";
import { build } from "vite";
import corpus from "../🧫️fixtures/📦️production-bundle/🔣️.json";

const root = resolve(import.meta.dirname, "../../../../..");

/** 📦️ A production Vite build of the cad runtime inlines the model-definition assets, so a bundled app never boots with an empty catalog. */
test("a production build of the cad runtime contains the shipped model-definition assets", async () => {
  const result = await build({
    root,
    logLevel: "silent",
    configFile: false,
    build: {
      write: false,
      minify: false,
      lib: { entry: join(root, corpus.entry), formats: ["es"], fileName: "runtime" },
      rollupOptions: { external: (id: string) => !id.startsWith(".") && !isAbsolute(id) },
    },
  });
  const outputs = (Array.isArray(result) ? result : [result]).flatMap(row => ("output" in row ? row.output : []));
  const code = outputs.map(chunk => ("code" in chunk ? chunk.code : "")).join("\n");
  for (const id of [...corpus.interactionIds, ...corpus.manifestIds]) expect(code, id).toContain(`"${id}"`);
  const source = readFileSync(join(root, corpus.entry), "utf8");
  expect(source).not.toContain("typeof import.meta.glob");
});
