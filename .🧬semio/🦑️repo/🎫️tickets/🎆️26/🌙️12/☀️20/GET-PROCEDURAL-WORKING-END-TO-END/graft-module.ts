/** 🌱️ Replaces one packaged component of a finished trial site by a newer build of the same source cut: `graft-module.ts <site> <copy> <modules root> <module folder>...`; example layouts are the only descriptor change it is meant for; an extension module's shim imports are pointed at the plugin modules' vendor folder. */
import { cpSync, existsSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
const [site, copy, modules, ...folders] = process.argv.slice(2) as [string, string, string, ...string[]];
const M = "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site";
const { hashCores } = await import(`${M}/📦️cache/🟦️.ts`);
const { stripWasm } = await import(`${M}/✂️strip/🟦️.ts`);
const { SITE_FILE, siteBuild, siteFiles, checkSite } = await import(`${M}/🔎️check/🟦️.ts`);
const { SITE_MANIFEST } = await import(`${M}/🟦️.ts`);
if (existsSync(copy)) rmSync(copy, { recursive: true });
cpSync(site, copy, { recursive: true, mode: 2 });
const description = JSON.parse(readFileSync(join(copy, SITE_FILE), "utf8"));
for (const folder of folders) {
  const component = description.components.find((row: { directory: string }) => row.directory.endsWith(`/${folder}`));
  if (!component) throw new Error(`${folder} is not in the site`);
  const target = join(copy, component.directory), source = join(modules, folder), kept = readdirSync(target);
  for (const name of kept.filter((name) => name.endsWith(".wasm.gz.bin"))) rmSync(join(target, name));
  for (const name of kept.filter((name) => !name.endsWith(".wasm.gz.bin") && name !== "🌉️bridge.js")) cpSync(join(source, name), join(target, name));
  const cores = readdirSync(source).filter((name) => /\.core\d*\.wasm$/u.test(name));
  for (const name of cores) cpSync(join(source, name), join(target, name));
  stripWasm(target, cores);
  const factory = readdirSync(target).find((name) => name.endsWith("_component.js"))!;
  let text = readFileSync(join(target, factory), "utf8");
  for (const name of cores) {
    writeFileSync(join(target, `${name}.gz.bin`), gzipSync(readFileSync(join(target, name)), { level: 9 }));
    rmSync(join(target, name));
    if (!text.includes(`${name}.gz.bin`)) text = text.replaceAll(name, `${name}.gz.bin`);
  }
  if (!existsSync(join(target, "../🪞️vendor"))) text = text.replaceAll("'../🪞️vendor/", "'../../🔌️plugin-modules/🪞️vendor/");
  writeFileSync(join(target, factory), text);
  const names: string[] = await hashCores(target, readdirSync(target));
  for (const [variant, paths] of Object.entries(description.firstLoad) as [string, string[]][]) {
    if (!paths.some((path) => path.startsWith(`${component.directory}/`))) continue;
    description.firstLoad[variant] = [...names.map((name) => `${component.directory}/${name}`), ...paths.filter((path) => !path.startsWith(`${component.directory}/`))];
  }
}
description.files = siteFiles(copy).filter((file: { path: string }) => file.path !== SITE_FILE);
description.build = await siteBuild(copy, description.files);
writeFileSync(join(copy, SITE_FILE), `${JSON.stringify(description, null, 1)}\n`);
for (const finding of await checkSite(copy, SITE_MANIFEST)) console.log(finding.kind, finding.path, finding.detail);
console.log(description.build);
