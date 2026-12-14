/** 🧊️ Runs the release-build scenario of `🌐️site/🧪️tests/🧊️model-split` outside vitest with the same assertions (needed because `repo test-file` alone holds 2 GB): bun split.ts */
import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { build } from "vite";
import { repositoryCachePartitionRootDataV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
const site = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🧪️tests/🧊️model-split";
const config = resolve(site, "../../🏗️builder/🌐️vite/🟦️.ts");
const out = mkdtempSync(join(tmpdir(), "staffage-split-"));
process.env.SEMIO_VITE_CACHE_DIRECTORY = join(repositoryCachePartitionRootDataV1(resolve(site, "../../../../../.."), "products"), "vite-staffage-split");
let failed = 0;
try {
  await build({ configFile: config, mode: "release", logLevel: "silent", build: { outDir: out, emptyOutDir: true, write: true } });
  const html = readFileSync(join(out, "index.html"), "utf8");
  const entry = /src="\/assets\/([^"]+\.js)"/u.exec(html)![1]!;
  const chunks = Object.fromEntries(readdirSync(join(out, "assets")).filter((name) => name.endsWith(".js") && !name.startsWith("🔣️")).map((name) => [name, readFileSync(join(out, "assets", name), "utf8")]));
  const has = (needle: string): string[] => Object.entries(chunks).filter(([, text]) => text.includes(needle)).map(([name]) => name);
  for (const marker of ["#version 300 es", "KHR_materials_variants", "FBXHeaderExtension", "semio-stage", "staffage volume/v2", "Removing hidden surfaces", "semio.model/v1"]) {
    const found = has(marker);
    const ok = !found.includes(entry) && found.length > 0;
    if (!ok) failed += 1;
    console.log(ok ? "PASS" : "FAIL", marker, found.length, "chunks");
  }
} finally {
  rmSync(out, { recursive: true, force: true });
}
process.exit(failed ? 1 : 0);
