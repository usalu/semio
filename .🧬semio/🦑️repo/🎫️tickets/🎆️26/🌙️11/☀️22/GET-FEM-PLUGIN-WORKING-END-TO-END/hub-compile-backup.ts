import {readFile,mkdir,writeFile} from "node:fs/promises";import {dirname,join} from "node:path";import {createHash} from "node:crypto";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {blobPathV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const root="C:/semio",store=(JSON.parse(await readFile(join(root,".cache/f/machine.json"),"utf8")) as {storeRoot:string}).storeRoot;
const tables=tablesV1();await loadLocal(localPathsV1(root),tables,"read");const {manifest,book}=tables;
for(const p of process.argv.slice(2)){const id=book.find(p)!;const sha=manifest.shaAt(id)!;const b=await readFile(blobPathV1(store,sha));
 const ok=createHash("sha256").update(b).digest("hex")===sha;const t=join("C:/t/sync-backup-2026-12-11/agent4",p);await mkdir(dirname(t),{recursive:true});await writeFile(t,b);console.log(ok,p.slice(-60))}
