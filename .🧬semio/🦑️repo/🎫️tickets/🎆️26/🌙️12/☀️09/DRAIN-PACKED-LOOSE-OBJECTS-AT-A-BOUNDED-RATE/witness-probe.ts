/** 🔬️ Read-only probe: loads the local replica state of a worktree and prints the loose witness facts of every kept pack. Usage: bun witness-probe.ts <worktree> */
import {lstat} from "node:fs/promises";
import {loadLocal,localPathsV1,tablesV1,absolute} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {packDirectoryV1,packPartsV1,readPackAuthorisationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️packgate/🟦️.ts";
const worktree=process.argv[2]!,tables=tablesV1();
await loadLocal(localPathsV1(worktree),tables,"read");
const {book,files,manifest}=tables,retire=readPackAuthorisationV1(worktree).retire;
const put=(id:number|undefined)=>id!==undefined&&manifest.operationAt(id)==="put";
for(const idx of book.packIndexIds()){
 const parts=packPartsV1(book.name(idx));
 if(parts===undefined||parts.extension!=="idx")continue;
 const pack=book.find(`${packDirectoryV1}${parts.stem}.pack`),keep=book.find(`${packDirectoryV1}${parts.stem}.keep`);
 const row=(id:number|undefined)=>id===undefined?"absent":`m=${manifest.operationAt(id)}@${manifest.hlcAt(id)} f=${files.live(id)?files.operationAt(id):"none"} same=${files.live(id)&&files.sameHlcAs(manifest,id)}`;
 const size=pack===undefined?-1:await lstat(absolute(worktree,book.name(pack))).then(i=>i.size,()=>-1);
 console.log(JSON.stringify({stem:parts.stem,pack:row(pack),idx:row(idx),keep:row(keep),disk:size,manifestBytes:pack===undefined?null:manifest.bytes[pack],retire:retire.has(parts.stem)}));
}
