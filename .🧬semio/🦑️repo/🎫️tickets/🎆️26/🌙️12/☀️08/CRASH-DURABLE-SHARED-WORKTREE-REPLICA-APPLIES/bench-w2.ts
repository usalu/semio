import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {book,manifest,files,queue}=tables;
for(const e of ["pack","idx","keep","rev"]){const id=book.find(`.git/objects/pack/pack-7f7b76c2803376f22e95ea365bbe1bd75cb994ac.${e}`);console.log(e,id,id===undefined?"":manifest.operationAt(id)+" live="+manifest.live(id)+" bytes="+manifest.bytes[id]+" files="+(files.live(id)?files.operationAt(id):"-")+" q="+queue.hasId(id)+" hlc="+manifest.hlcAt(id));}
