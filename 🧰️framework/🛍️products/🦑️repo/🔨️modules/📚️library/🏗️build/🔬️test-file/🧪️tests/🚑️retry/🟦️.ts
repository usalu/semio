import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {createTestFileRemoteV1} from "../../🌐️remote/🟦️.ts";

const root=resolve(process.env.SEMIO_WORKSPACE_ROOT??resolve(import.meta.dirname,"../../../../../../../../../../..")),memo=mkdtempSync(join(tmpdir(),"semio-retry-"));
afterAll(()=>{rmSync(memo,{recursive:true,force:true});});
const row=(status:string,extra:object={})=>({version:1,status:status==="passed"?"passed":status==="failed"?"failed":"incomplete",seconds:1,bail:false,counts:{passed:status==="passed"?1:0,failed:status==="failed"?1:0,skipped:0,notRun:status==="not-run"?1:0},files:[{file:"a.ts",mode:"plain",table:null,suite:"plain",status,seconds:1,...extra}]});
const fault=row("not-run",{notRun:"fault",fault:{exitCode:null,signal:"SIGKILL"},error:"no result"});

/** Each answer is one other machine; returns the outcome, what was claimed at each ask and the notices. */
const ask=async(answers:readonly ReturnType<typeof row>[])=>{
 const claimed:string[][]=[],notices:string[]=[];let claim:Set<string>|undefined;
 const offload=(async(input:{claim?:Set<string>})=>{claim=input.claim;const at=claimed.length;claimed.push([...input.claim??[]]);return{kind:"done",origin:"g1-m0"+at,seconds:1,exitCode:3,stderr:"",streamed:false,result:answers[Math.min(at,answers.length-1)]};}) as never;
 const port=(await createTestFileRemoteV1(root,{SEMIO_TEST_FILE_OFFLOAD:"always"},{memoRoot:join(memo,String(Math.random()).slice(2)),idle:async()=>3,offload}))!;
 const outcome=await port("a.ts",60000,{language:"en",notice:line=>notices.push(line)});
 return{outcome,claimed,notices,left:[...claim??[]]};
};

test("a run without a result is asked of another worker, with the faulted one claimed only for that ask",async()=>{
 const {outcome,claimed,notices,left}=await ask([fault,row("passed")]);
 expect(claimed).toEqual([[],["g1-m00"]]);
 expect(left).toEqual([]);
 expect(outcome).toMatchObject({kind:"ran",origin:"g1-m01"});
 expect(notices.join("\n")).toContain("gave no result on g1-m00");
});

test("when no worker gives a result the rows stay faults, never failed, after three asks",async()=>{
 const {outcome,claimed}=await ask([fault]);
 expect(claimed.length).toBe(3);
 expect(outcome.kind==="ran"&&outcome.result.files.map(file=>file.status)).toEqual(["not-run"]);
});

test("a worker that cannot meet a need is followed by another worker, and the rows stay unverified",async()=>{
 const unmet=row("skipped",{unverified:[{kind:"managed",id:"bazel"}],error:"managed tool bazel"});
 expect((await ask([unmet,row("passed")])).outcome).toMatchObject({kind:"ran",origin:"g1-m01"});
 const none=await ask([unmet]);
 expect(none.claimed.length).toBe(3);
 expect(none.outcome.kind==="ran"&&none.outcome.result.files.map(file=>file.status)).toEqual(["skipped"]);
});

test("a failed test is a verdict and is never asked again",async()=>{
 const {outcome,claimed}=await ask([row("failed",{error:"(fail) t"})]);
 expect(claimed.length).toBe(1);
 expect(outcome.kind).toBe("ran");
});
