/** 🧰️ A worktree whose compaction hold is released, for tests that compact an invented store. */
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {COMPACTION_HOLD_PATH_V1} from "../🟦️.ts";

/** 🔓️ Writes a release into `worktree`, or into a new one that goes with the process, and returns the worktree. */
export function releasedWorktreeV1(worktree?:string):string{
 const root=worktree??mkdtempSync(join(tmpdir(),"compaction-released-")),file=join(root,...COMPACTION_HOLD_PATH_V1.split("/"));
 if(worktree===undefined)process.on("exit",()=>rmSync(root,{recursive:true,force:true}));
 mkdirSync(dirname(file),{recursive:true});writeFileSync(file,JSON.stringify({version:1,held:false,since:"2026-12-28",reason:{en:"test",de:"Test"}}));
 return root;
}
