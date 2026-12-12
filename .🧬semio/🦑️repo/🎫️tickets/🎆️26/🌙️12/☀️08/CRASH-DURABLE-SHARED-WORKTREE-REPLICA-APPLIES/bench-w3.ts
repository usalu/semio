import {readFileSync} from "node:fs";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/prev"),tables,"read");
const paths=readFileSync("C:/t/rpb/touched3.txt","utf8").split("\n");
const p=paths[0]!;console.log(p,tables.book.find(p),tables.files.get(p),tables.manifest.get(p));
const q=paths[paths.length-1]!;console.log(q,tables.book.find(q),tables.files.get(q)?.sha256,tables.manifest.get(q)?.sha256);
let n=0;for(const id of tables.book.stageIds()){n++;}
console.log("count",tables.book.count);
