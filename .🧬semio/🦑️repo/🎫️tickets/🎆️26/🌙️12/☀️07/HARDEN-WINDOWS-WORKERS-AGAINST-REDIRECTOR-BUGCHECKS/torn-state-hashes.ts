/** 🧾️ Prints, as a `verify --json`-shaped report, the sha256 that this machine's replica state records for each path of a list (one tab-separated `size\tmtime\tpath` row per line, as `🗑️generated/nul-files.txt`): the content the replica believes it applied. Reads the state only (`loadLocal` in read mode); feeds `restore-torn-files.py` when the store fold of `verify` cannot run.
 * Usage: bun torn-state-hashes.ts <worktree> <list>
 * @see ../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts */
import {readFileSync} from "node:fs";
import {loadLocal,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {localPathsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/🟦️.ts";

const [worktree,list]=process.argv.slice(2) as [string,string],tables=tablesV1();
await loadLocal(localPathsV1(worktree),tables,"read");
const drift=readFileSync(list,"utf8").split(/\r?\n/u).filter(line=>line.trim()!=="").map(line=>line.split("\t").at(-1)!).map(path=>{
 const id=tables.book.find(path);
 return {path,kind:"content",expected:id===undefined||tables.files.operationAt(id)!=="put"?undefined:tables.files.shaAt(id),actual:"nul"};
});
console.log(JSON.stringify({version:1,source:"state",drift}));
