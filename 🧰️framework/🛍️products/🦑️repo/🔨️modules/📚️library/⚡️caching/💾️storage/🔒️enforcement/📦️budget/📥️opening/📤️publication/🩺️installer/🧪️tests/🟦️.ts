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

test("a rejected patchfile carries its reason key, error name and staged patch in the message",()=>{
 const stderr="Resolving dependencies\nResolved, downloaded and extracted [2]\nerror: failed to parse patchfile: hunk_header_integrity_check_failed\nerror: failed to apply patchfile (patches/1.patch)\n",
  error=repositoryDependencyInstallerFailureV1("Fixed current dependency installer failed",".",{status:1,signal:null,stdout:"x",stderr}),cause=error.cause as Record<string,unknown>;
 expect(error.message).toBe("Fixed current dependency installer failed: patchfile rejected by installer (hunk_header_integrity_check_failed, patches/1.patch)");
 expect(cause.reason).toBe("installer-reported-patchfile-invalid");expect(cause.detail).toBe("hunk_header_integrity_check_failed");expect(cause.patch).toBe("patches/1.patch");
 expect(cause.stderrSha256).toBe(createHash("sha256").update(stderr).digest("hex"));
 expect(cause.stderrSha256).toBe("f70b646e3744ae192c6a555e2d73ee354511efba8232038caf0cfefbf74a7796");
});

test("an unrecognised failure still names its exit status or signal",()=>{
 const run=(status:number|null,signal:string|null)=>repositoryDependencyInstallerFailureV1("Failed","s",{status,signal,stdout:"",stderr:"error: network failed\n"}).message;
 expect(run(2,null)).toBe("Failed: exit 2");expect(run(1,"SIGKILL")).toBe("Failed: signal SIGKILL");
 expect(run(1,null)).not.toContain("network");
});
