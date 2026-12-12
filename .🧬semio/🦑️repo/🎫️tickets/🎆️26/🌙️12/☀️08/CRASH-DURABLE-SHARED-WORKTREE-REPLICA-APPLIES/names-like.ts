import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const paths=localPathsV1("C:/semio"),tables=tablesV1();await loadLocal(paths,tables,"read");const {manifest,book,files,queue}=tables;
const needle=process.argv[2]!;
for(const id of manifest.ids()){const n=book.name(id);if(n.includes(needle))console.log(manifest.operationAt(id),manifest.hlcAt(id),manifest.live(id)?"live":"dead",files.live(id)?"known":"unknown",queue.hasId(id)?"Q":"-",JSON.stringify(n),manifest.targets.get(id), [...n.slice(n.indexOf("scene")-6)].map(c=>c.codePointAt(0)!.toString(16)).join(" ").slice(0,200));}
