import {readFile} from "node:fs/promises";
import {resolve,relative} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {parsePatch,applyPatch} from "diff";
import assert from "node:assert/strict";
const root=process.cwd(), overlay=new Map<string,Buffer>();
for(const item of parsePatch(await Bun.file(import.meta.dir+"/e4-portable-owner-draft.patch").text())){
 const old=item.oldFileName!.replace(/^a\//,""),next=item.newFileName!.replace(/^b\//,"");
 const before=(await readFile(resolve(root,old))).toString(); const after=applyPatch(before,item,{fuzzFactor:0});assert.notEqual(after,false); overlay.set(resolve(root,next),Buffer.from(after as string));
}
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
overlay.set(resolve(root,base+"🔀️file-transfer/🌧️portable-capture/📝️stage.rs"),await readFile(resolve(root,base+"🖥️editor-impl/🌧️portable-capture/📝️stage.rs")));
for(const name of ["🧪️stage.rs","🧪️stage.json","🧪️stage.test.ts"])overlay.set(resolve(root,base+"🔀️file-transfer/🌧️portable-capture/"+name),await readFile(resolve(root,base+"🖥️editor-impl/🌧️portable-capture/"+name)));
const cfg=["test","debug_assertions","target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=abort",...["8","16","32","64","ptr"].map(x=>"target_has_atomic="+x)];
for(const sub of ["", "🔀️file-transfer/"]){const dir=resolve(root,base+sub+"📦️packages/🦀️rust"),entry=resolve(root,base+sub+"🦀️.rs");const rows=await readRustSourceClosureV1([entry],root,cfg,async path=>{try{return overlay.get(path)??await readFile(path)}catch{return null}},{manifestDirectory:dir,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);console.log(sub||"editor",JSON.stringify(rustSourceCountsV1(rows)))}
