import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,relative } from "node:path";
import { releaseRunId } from "./release-run-cut";

export type RepoLockRun = Readonly<{
 id:string;state:string;exitCode?:number;startedAtMs:number;finishedAtMs?:number;command:string;
}>;

/** 🧾 Requires a completed, direct canonical lock run for the release stage. */
export function canonicalLockRun(run:RepoLockRun,command:string):RepoLockRun{
 assert.equal(run.command,command,"Expected the direct canonical stage lock");
 assert(run.state==="finished"&&run.exitCode===0&&typeof run.finishedAtMs==="number"&&run.finishedAtMs>=run.startedAtMs,"The registry recovery did not pass");
 return run;
}

/** 🪪 Verifies the explicitly selected lock producer in its Repo record. */
export async function requireCurrentLockRecovery(root:string,ticket:string,lockRun:string):Promise<RepoLockRun>{
 assert.match(lockRun,releaseRunId);
 const run=JSON.parse(await readFile(join(root,".cache","f","runs",lockRun,"run.json"),"utf8")) as RepoLockRun;
 assert.equal(run.id,lockRun);
 const stage=join(relative(root,ticket),"🗑️generated","lz");
 return canonicalLockRun(run,"repo stage lock "+stage);
}
