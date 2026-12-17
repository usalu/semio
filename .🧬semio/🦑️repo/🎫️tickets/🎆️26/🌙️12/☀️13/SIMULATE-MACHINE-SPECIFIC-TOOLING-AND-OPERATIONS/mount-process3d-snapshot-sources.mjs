import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const snapshot = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot";
const sources = snapshot + "/🗣️sources";
const packagePath = sources + "/📦️packages/🦀️rust";
const name = "semio-s-artifact-process-process3d-snapshot-sources";
const namespace = name.replaceAll("-", "_");
const main = "semio-s-artifact-process-process3d";
const edits = [];
const once = (s, find, next) => {
  assert.equal(s.split(find).length, 2, find);
  return s.replace(find, next);
};
async function edit(path, transform) {
  const before = await readFile(path, "utf8");
  edits.push([path,before,transform(before)]);
}
async function add(path, contents) {
  assert(Buffer.byteLength(resolve(path)) <= 256, path);
  assert(!(await Bun.file(path).exists()), path);
  edits.push([path,null,contents]);
}
const dialects = [["typescript","🟦️.ts"],["graphql","🔗️.graphql"],["json_schema","🔣️.json"],["proto","🛰️.proto"]];
let dialectBytes = 0;
for (const [,file] of dialects) dialectBytes += (await readFile(root+"/"+snapshot+"/"+file)).byteLength;
const source = "//! 🗣️ Published Process3D snapshot schema text. The Rust snapshot records remain owned by their model packages.\n\n" +
  dialects.map(([field,file]) => "pub const "+field.toUpperCase()+": &str = include_str!(\"../"+file+"\");").join("\n")+"\n";
await add(root+"/"+sources+"/🦀️.rs", source);
await add(root+"/"+packagePath+"/Cargo.toml", '[package]\nworkspace = "../../'+snapshot.split("/").map(()=>"..").join("/")+'/.."\nname = "'+name+'"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "Published Process3D snapshot schema sources"\n\n[package.metadata.semio]\nrole = "library"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n');
await edit(root+"/🦀️.rs", s => {
  for (const [field,file] of dialects) s=once(s, field+': include_str!("'+snapshot+'/'+file+'")',field+": "+namespace+"::"+field.toUpperCase());
  return s;
});
await edit(root+"/📦️packages/🦀️rust/Cargo.toml", s => once(s, "[dependencies]\n", "[dependencies]\n"+name+" = { workspace = true }\n"));
await edit(root+"/Cargo.toml", s => {
  const marker = '    "'+snapshot+'/🧱️records/📦️packages/🦀️rust",';
  s = once(s, marker, marker+'\n    "'+packagePath+'",');
  return once(s,"[workspace.dependencies.semio-s-artifact-process-process3d-records]", "[workspace.dependencies."+name+"]\npath = \""+packagePath+"\"\n\n[workspace.dependencies.semio-s-artifact-process-process3d-records]");
});
for (const path of [root+"/Cargo.lock","🌎️hub/Cargo.lock"]) await edit(path, s => {
  const start = s.indexOf('name = "'+main+'"\n');
  const end = s.indexOf("[[package]]", start);
  assert(start>=0&&end>start);
  const old = s.slice(start,end);
  s = s.slice(0,start)+once(old,' "'+main+'-mutations",',' "'+main+'-mutations",\n "'+name+'",')+s.slice(end);
  const next = Array.from(s.matchAll(/\[\[package\]\]\nname = "([^"]+)"/g)).find(m=>m[1]>name);
  assert(next);
  return s.slice(0,next.index)+'[[package]]\nname = "'+name+'"\nversion = "0.1.0"\n\n'+s.slice(next.index);
});
const manifest = edits.find(([path])=>path===root+"/"+packagePath+"/Cargo.toml");
assert.equal(resolve(dirname(manifest[0]),Bun.TOML.parse(manifest[2]).package.workspace), resolve(root));
const entry = edits.find(([path])=>path===root+"/🦀️.rs");
const measure = async (text, directory) => Buffer.byteLength(text) + (await Promise.all(
  Array.from(text.matchAll(/include_str!\("([^"]+)"\)/g), result => readFile(directory+"/"+result[1]))
)).reduce((count, item)=>count+item.byteLength,0);
const before = await measure(entry[1],root);
const after = await measure(entry[2],root);
assert(before > 262144);
assert(after < 262144);
assert(dialectBytes + Buffer.byteLength(source) < 262144);
for (const [path,prev,value] of edits) {
  if (path.endsWith(".lock") || path.endsWith(".toml")) Bun.TOML.parse(value);
  if (!Bun.argv.includes("--apply")) continue;
  assert.equal(prev===null ? await Bun.file(path).exists() : await readFile(path,"utf8"),prev===null? false:prev,path);
  await mkdir(dirname(path),{recursive:true});
  await writeFile(path,value);
}
console.log(JSON.stringify({before,after,projection:dialectBytes+Buffer.byteLength(source),files:edits.length,applied:Bun.argv.includes("--apply")}));
