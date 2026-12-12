import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const paths=localPathsV1("C:/semio"),tables=tablesV1();
await loadLocal(paths,tables,"read");
const {files,book,manifest}=tables;
for(const p of process.argv.slice(2)){const id=book.find(p);console.log(JSON.stringify({p:p.slice(-50),known:id!==undefined&&files.live(id)&&files.operationAt(id)==="put"?files.shaAt(id):null,manifest:id!==undefined&&manifest.live(id)&&manifest.operationAt(id)==="put"?manifest.shaAt(id):null}));}
