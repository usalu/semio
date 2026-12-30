import {readFileSync,existsSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import assert from "node:assert/strict";
import {parsePatch,applyPatch} from "diff";
const dir=dirname(fileURLToPath(import.meta.url));
const patches=parsePatch(readFileSync(resolve(dir,"central-air-export-live-draft.patch"),"utf8"));
assert.equal(patches.length,6);
const overlay=new Map<string,string>();
for(const p of patches){
 const dest=p.newFileName!.replace(/^b\//,"");const path=resolve(dest);
 assert(path.length<=256,dest);const creating=p.oldFileName==="/dev/null";
 if(creating)assert(!existsSync(path));
 const old=creating?"":readFileSync(resolve(p.oldFileName!.replace(/^a\//,"")),"utf8");
 const value=applyPatch(old,p,{fuzzFactor:0});assert.notEqual(value,false,dest);overlay.set(dest,value as string);
}
const find=(suffix:string)=>{const entry=[...overlay].find(([name])=>name.endsWith(suffix));assert(entry,suffix);return entry[1];};
const enc=find("🧬️encoder/🦀️.rs"),owner=find("🧬️encoder/🌬️cav/🦀️.rs"),bridge=find("🌉️bridge/🦀️.rs"),idf=find("⚡️idf/🦀️.rs"),editor=find("🔀️file-transfer/🦀️.rs"),tests=find("🧬️encoder/🧪️cav/🦀️.rs");
assert(enc.indexOf("encode_hvac(model")<enc.indexOf("cav_export::write_cav"));
assert(enc.includes("epjson.air-system-unsupported")&&enc.includes("report_unwritten(model, &mut diagnostics, cav_written)"));
assert(owner.indexOf("let mut next=document.clone()")<owner.indexOf("*document=next;Ok(())"));
assert(bridge.includes('ends_with("-unsupported")')&&!bridge.includes("require_central_air_supported"));
assert.equal((idf.match(/require_idf_air_supported\(&document/g)||[]).length,2);
assert(editor.includes('format == "idf" && has_air')&&editor.includes('export::epjson::serialize_bytes(snapshot).map_err'));
assert(tests.includes("epjson_from_model_json")&&tests.includes("idf_from_model_json")&&tests.includes("nonfinite_fan_never_commits_a_graph"));
console.log("PASS six exact-live files, public refusal order and atomic staged-commit anchors");
