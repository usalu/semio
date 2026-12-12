import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const paths=localPathsV1("C:/semio"),tables=tablesV1();await loadLocal(paths,tables,"read");const {manifest,book,files}=tables;
const names:string[]=[];for(let id=0;id<book.count;id++){const p=book.name(id);if(p.includes("active-closure-status-dec11.md")){console.log(id,[...p].map(c=>c.codePointAt(0)!.toString(16)).join(" ").slice(0,400),manifest.live(id)?manifest.operationAt(id):"-",manifest.live(id)?manifest.entryAt(id).target:"");}}
