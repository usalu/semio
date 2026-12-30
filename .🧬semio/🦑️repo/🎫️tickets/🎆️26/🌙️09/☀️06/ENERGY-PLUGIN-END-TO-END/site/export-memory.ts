/** 🧮️ Compares exporter peak RSS and output identity on a fixed disk-backed input. */
import {createHash} from "node:crypto";
import {closeSync, ftruncateSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import fixture from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";

const root = resolve(process.argv[2] ?? process.cwd());
const {exportStaticSite} = await import(join(root, "🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts"));
const generated = resolve(import.meta.dirname, "../🗑️generated");
mkdirSync(generated, {recursive: true});
const temporary = mkdtempSync(join(generated, "export-rss-"));
try {
  const distribution = join(temporary, "dist"), site = join(temporary, "out");
  for (const [name, content] of Object.entries(fixture.distribution)) {
    const file = join(distribution, name);
    mkdirSync(dirname(file), {recursive: true});
    writeFileSync(file, content);
  }
  const cores = join(distribution, "🔌️plugin-modules", "energy");
  mkdirSync(cores, {recursive: true});
  for (let index = 0; index < 4; index++) {
    const file = openSync(join(cores, `fixture-${index}.bin`), "w");
    try {ftruncateSync(file, 12 * 1024 * 1024);} finally {closeSync(file);}
  }
  const started = performance.now();
  const result = await exportStaticSite(distribution, site, "energy", [], undefined, []);
  const release = readFileSync(join(site, "release.json"));
  console.log(JSON.stringify({bytes: result.bytes, count: result.count, release: createHash("sha256").update(release).digest("hex"), peakKiB: process.resourceUsage().maxRSS, milliseconds: Math.round(performance.now() - started)}));
} finally {rmSync(temporary, {recursive: true, force: true});}
