import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
import vectors from "./🔣️.json" with {type:"json"};
import {repositoryDependencyInstallerFailureV1} from "../🟦️.ts";

test("installer evidence is allowlisted, bounded and retains terminal identity",()=>{
 const db=new Database(":memory:");
 try{for(const row of vectors){
  const terminal={status:row.status,signal:row.signal,stdout:"private stdout",stderr:row.stderr},error=repositoryDependencyInstallerFailureV1("Fixed installer failed","scope",terminal),cause=error.cause as Record<string,unknown>;
  expect(cause.reason==="installer-reported-no-space",row.id).toBe(row.reported);
  const oracle=db.query<{observed:number},[number|null,number|null,string|null,string]>("select (? is not null and ? <> 0 and ? is null and exists (select 1 from json_each(?) where value = 'ENOSPC: no space left on device' or value glob 'ENOSPC: no space left on device:*' or value = 'error: ENOSPC: no space left on device' or value glob 'error: ENOSPC: no space left on device:*')) observed").get(row.status,row.status,row.signal,JSON.stringify(row.stderr.split(/\r?\n/u)))!;
  expect(cause.reason==="installer-reported-no-space",row.id).toBe(oracle.observed===1);
  expect(error.message.includes("ENOSPC"),row.id).toBe(row.reported);
  expect(cause.status).toBe(row.status);expect(cause.signal).toBe(row.signal);
  expect(cause.stdoutSha256).toBe(createHash("sha256").update(terminal.stdout).digest("hex"));
  expect(cause.stderrSha256).toBe(createHash("sha256").update(row.stderr).digest("hex"));
  expect(db.query<{found:number},[string,string]>("select instr(?, ?) found").get(JSON.stringify({message:error.message,cause}),"SECRET")!.found).toBe(0);
 }}finally{db.close();}
});
