import {existsSync} from "node:fs";
import {join,dirname} from "node:path";
import {loadLocal,localPathsV1,tablesV1,applyClassV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const root="C:/semio",tables=tablesV1();await loadLocal(localPathsV1(root),tables,"read");
const {manifest,book,queue}=tables;const dirs=new Set<string>();let tree=0,absent=0;
for(const id of queue.snapshot()){
 const path=book.name(id);if(path.startsWith(".git/")||path.startsWith(".cache/"))continue;tree++;
 if(manifest.operationAt(id)!=="put")continue;
 if(!existsSync(join(root,path)))absent++;
 const name=path.slice(path.lastIndexOf("/")+1);
 if((name==="Cargo.toml"||name==="package.json")&&!existsSync(join(root,path)))dirs.add(dirname(path));
}
console.log(JSON.stringify({queuedTree:tree,absentPuts:absent,missingManifestDirs:dirs.size}));
for(const d of dirs)console.log(d);
