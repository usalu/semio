/** 🔬 Checks whether R372's declared test closure hashes either planned source postimage. */
import assert from "node:assert/strict";
import {existsSync,readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import ts from "typescript";
const root=import.meta.dirname;
const roots=["ifc-r368-normal-open-browser.test.ts","ifc-texture-owned-preview-browser.test.ts","ifc-r369-diagnostics-browser.test.ts","ifc-texture-signed-browser.test.ts","ifc-texture-signed.test.ts","ifc-r370-test-binding.ts","ifc-r370-predecessor.json","ifc-texture-pn-browser.test.ts","ifc-texture-pn.test.ts","ifc-texture-pn-duplicates.test.ts","ifc-texture-quarter-turn-browser.test.ts","ifc-texture-quarter-turn.test.ts","ifc-r372-source-cut.test.ts","ifc-r372-test-binding.ts","ifc-r372-predecessor.json","ifc-r372-delta.ts","ifc-texture-quarter-turn-overlay.ts","ifc-texture-pn-overlay.ts","ifc-r372-evidence.ts","ifc-r372-evidence.test.ts","ifc-r372-browser-registry.test.ts","ifc-r372-qualify-publish.ts","ifc-r372-publication-journal.test.ts","ifc-r372-publication-resume.test.ts","ifc-pages-stage-journal.test.ts"].map(f=>resolve(root,f));
const skip=new Set(["ifc-r369-browser-sweep.ts","ifc-r370-browser-sweep.ts","ifc-r372-browser-sweep.ts"].map(f=>resolve(root,f)));
const pending=[...roots],seen=new Set<string>(),parents=new Map<string,string>();
for(const file of pending){if(seen.has(file))continue;seen.add(file);const bytes=readFileSync(file);
 if(skip.has(file)||!/[.](?:ts|tsx|mjs|js)$/u.test(file))continue;
 for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles){if(!entry.fileName.startsWith("."))continue;const path=resolve(dirname(file),entry.fileName),choices=[path,path+".ts",path+".tsx",path+".json",path+".mjs",path.replace(/[.]js$/u,".ts")],found=choices.find(candidate=>existsSync(candidate));assert.ok(found,"Missing "+entry.fileName);if(!parents.has(found))parents.set(found,file);pending.push(found);}
}
const io=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
const targets=["indexed-uv.ts","texture-compose.ts"].map(f=>resolve(io,f));
const trace=(path:string)=>{const chain=[path],seen=new Set(chain);while(parents.has(path)){path=parents.get(path)!;if(seen.has(path))break;chain.push(path);seen.add(path);}return chain;};
console.log(JSON.stringify({closure:seen.size,plannedSources:targets.map(path=>({path,hashed:seen.has(path),chain:trace(path)})),baseline:"R366 base and additions are ticket-only by their own guard"}));
