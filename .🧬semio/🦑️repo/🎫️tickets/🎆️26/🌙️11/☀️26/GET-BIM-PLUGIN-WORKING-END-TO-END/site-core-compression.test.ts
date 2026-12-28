import { test, expect } from "bun:test";
import { createRequire } from "node:module";
import { gunzipSync } from "node:zlib";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { copyBrowserArtifacts } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🟦️.ts";
import { gzipSiteCoresV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts";
import vectors from "./site-core-compression-vectors.json" with { type: "json" };
import schema from "./site-core-compression-schema.json" with { type: "json" };
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🌐️site/🔣️.json" with { type: "json" };
import contribution from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🧬️schema/🔣️.json" with { type: "json" };
import siteSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };

const require = createRequire(import.meta.url), Ajv = require("ajv"), { gunzipSync: independentGunzip } = require("fflate");
test("site declaration chooses existing gzip delivery only for release", async () => {
  const ajv = new Ajv({ strict: false });
  expect(ajv.validate(schema, vectors)).toBe(true);
  expect(ajv.validate(siteSchema, site)).toBe(true);
  expect(site.staticLocalStorage).toBe(true);
  expect(require("picomatch")(contribution.ownerRoot + "/**/*")(contribution.site)).toBe(true);
  for (const row of vectors) expect(gzipSiteCoresV1(row.profile as "prototype" | "release", { staticLocalStorage: row.site }, row.staticSite)).toBe(row.compressed);
  expect(gzipSiteCoresV1("release", undefined, false)).toBe(false);
});
test("selected production cooker preserves the exact core and loader", async () => {
  const generated = join(import.meta.dirname, "🗑️generated"); await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "cores-"));
  try {
    const source = join(root, "source"), output = join(root, "out"); await mkdir(source);
    const bytes = Buffer.from("0061736d01000000", "hex"), name = "sample.core.wasm";
    await writeFile(join(source, name), bytes);
    await writeFile(join(source, "sample.js"), `export function instantiate(getCoreModule, imports, instantiateCore, options) { return getCoreModule('sample.core.wasm'); }`);
    await writeFile(join(source, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: "fixture", files: [name, "sample.js"] }));
    await copyBrowserArtifacts(output, [{ root: source, destination: "modules", owner: "fixture" }], { gzipComponentCores: gzipSiteCoresV1("release", { staticLocalStorage: true }, false) });
    const encoded = await readFile(join(output, "modules", name + ".gz.bin"));
    expect(gunzipSync(encoded)).toEqual(bytes);
    expect(createHash("sha256").update(independentGunzip(encoded)).digest("hex")).toBe(createHash("sha256").update(bytes).digest("hex"));
    expect(await readFile(join(output, "modules", "sample.js"), "utf8")).toContain("sample.core.wasm.gz.bin");
    expect(await readFile(join(output, "modules", name)).catch(() => undefined)).toBeUndefined();
  } finally { await rm(root, { recursive: true, force: true }); }
});
