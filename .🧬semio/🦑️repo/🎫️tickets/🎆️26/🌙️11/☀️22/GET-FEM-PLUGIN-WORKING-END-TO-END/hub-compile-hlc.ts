import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/semio"),tables,"read");const {manifest,book}=tables;
for(const p of process.argv.slice(2)){const id=book.find(p);if(id===undefined){console.log("none",p);continue}console.log(manifest.operationAt(id),new Date(Number(manifest.hlcAt(id).split("-")[0])).toISOString().slice(5,19),manifest.hlcAt(id).split("-").pop(),p.slice(-70))}
