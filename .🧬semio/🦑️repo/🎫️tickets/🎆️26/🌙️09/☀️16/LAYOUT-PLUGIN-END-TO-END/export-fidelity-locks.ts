import { readFileSync, writeFileSync } from "node:fs";
const layout = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock";
const bridge = "✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock";
const paths = [layout, bridge, "🌎️hub/Cargo.lock", "✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock"];
const source = readFileSync(layout, "utf8");
const blocks = (text: string) => text.split(/(?=\[\[package\]\]\n)/u);
const packageBlock = (parts: string[], name: string, version?: string) => parts.find(part => part.startsWith(`[[package]]\nname = "${name}"\n`) && (!version || part.includes(`\nversion = "${version}"\n`)));
for (const path of paths) {
 let text = readFileSync(path, "utf8");
 let parsed = Bun.TOML.parse(text) as {package: {name:string;version:string;dependencies?:string[]}[]};
 if (path === bridge) {
  for (const [name, oldVersion, newVersion] of [["bitflags","2.13.2","1.3.2"],["png","0.18.1","0.17.16"]]) {
   const versions = parsed.package.filter(item => item.name === name).map(item => item.version);
   if (!versions.includes(oldVersion)) throw Error(`${path}: unexpected ${name} versions`);
   if (!versions.includes(newVersion)) {
    text = text.replaceAll(`\n "${name}",`, `\n "${name} ${oldVersion}",`);
    const added = packageBlock(blocks(source), name, newVersion);
    if (!added) throw Error(`source missing ${name} ${newVersion}`);
    const current = packageBlock(blocks(text), name, oldVersion);
    if (!current) throw Error(`target missing ${name} ${oldVersion}`);
    text = text.replace(current, added + current);
   }
  }
  parsed = Bun.TOML.parse(text) as typeof parsed;
  if (!parsed.package.some(item => item.name === "tiny-skia")) {
   const added = packageBlock(blocks(source), "tiny-skia", "0.11.4");
   const following = packageBlock(blocks(text), "tiny-skia-path", "0.11.4");
   if (!added || !following) throw Error("tiny-skia blocks missing");
   text = text.replace(following, added + following);
  }
 }
 const original = packageBlock(blocks(text), "semio-s-artifact-layout-layout-engine-export");
 if (!original) throw Error(`${path}: export package missing`);
 const match = original.match(/dependencies = \[\n([\s\S]*?)\n\]/u);
 if (!match) throw Error(`${path}: export dependencies missing`);
 const rows = match[1].split("\n");
 for (const name of ["semio-framework-test-fixtures", "serde_json", "tiny-skia", "ttf-parser"]) {
  if (!rows.some(row => row.trim() === `"${name}",`)) rows.push(` "${name}",`);
 }
 rows.sort((a,b) => a.localeCompare(b, "en"));
 const replacement = original.replace(match[0], `dependencies = [\n${rows.join("\n")}\n]`);
 text = text.replace(original, replacement);
 Bun.TOML.parse(text);
 writeFileSync(path, text);
 console.log(path);
}
