/** 🪪 Rebuild the parent identity vectors from independently observed fixture facts. */
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, posix, resolve } from "node:path";
import { createRequire } from "node:module";
const workspace = process.env.SEMIO_WORKSPACE_ROOT;
const modules = resolve(process.argv[2]);
const require = createRequire(join(workspace, "package.json"));
const glob = require("fast-glob");
const read = path => JSON.parse(readFileSync(path, "utf8"));
const contract = read(join(modules, "🗂️codebase/🧪️tests/🧫️fixtures/artifact-parent-prefix.json"));
const emojis = read(join(modules, "🪪️identity/🧬️schema/🔣️entity-emojis.json"));
const physical = mkdtempSync(join(import.meta.dir, "🗑️generated", "prefix-"));
const emoji = key => {
 const base = emojis.entities[key].replace(/[\uFE0E\uFE0F]/gu, "");
 return emojis.textDefaultEmojis.some(marker => base.includes(marker)) ? base + "\uFE0F" : base;
};
try {
 for (const {path,content} of contract.files) {
  const target=join(physical,path);
  mkdirSync(dirname(target),{recursive:true});
  writeFileSync(target,content);
 }
 const paths = glob.sync("**/*",{cwd:physical,onlyFiles:true}).map(path=>path.normalize("NFC"));
 assert.deepEqual(paths.sort(),contract.files.map(row=>row.path).sort());
 const marker = /^(?:package\.json|pyproject\.toml|go\.mod|Cargo\.toml)$/u;
 const observed = contract.cases.map(item=>{
  const components=item.folder.split("/");
  const expected=item.folders;
  const start=components.length-expected.length;
  const names=expected.map((_,index)=>{
   const directory=components.slice(0,start+index+1).join("/");
   const required=paths.some(path=>posix.dirname(path)===directory&&marker.test(path.slice(directory.length+1)));
   const spelling=components[start+index].toLowerCase();
   return [required?"folder-required":"folder-organization",spelling];
  });
  assert.deepEqual(names,expected);
  assert.ok(paths.includes(item.file));
  const folder=(item.bundle??"")+names.map(([kind,name])=>emoji(kind)+name).join("");
  const id=folder+emoji("file-code")+"probe";
  return {folder,id,uri:"repo://file/"+id};
 });
 console.log(JSON.stringify({kind:"passed",observed}));
} finally {
 rmSync(physical,{recursive:true,force:true});
}
