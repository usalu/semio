import {Database} from "bun:sqlite";
import {readFileSync,existsSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [entry,fixture,suffix,mode,value]=process.argv.slice(2);
const {declareHostCapacityNeedV1:declare,markHostCapacityPhaseV1:mark}=await import(pathToFileURL(entry).href);
if(mode==="worker")process.exit(declare(process.env,Number(value))?0:1);
if(mode==="phase")process.exit(mark(process.env,"execution",()=>Number(value))?0:1);
const {declarations,maximumAfterEach,invalid}=JSON.parse(readFileSync(fixture,"utf8"));
const grant=process.env.SEMIO_HOST_CAPACITY_GRANT!, gate=process.env.SEMIO_HOST_CAPACITY_DIRECTORY!;
const sidecar=join(gate,"grants",grant+suffix);
const probe=process.env.SEMIO_GRANT_REPORT_PROBE;
if(probe){
 writeFileSync(join(probe,"grant"),grant);
 const deadline=Date.now()+15000;
 while(!existsSync(join(probe,"checked")) && Date.now()<deadline)await Bun.sleep(10);
 if(!existsSync(join(probe,"checked")))throw Error("Foreign declaration check timed out");
}
const db=new Database(":memory:");
db.exec("CREATE TABLE demand(mb INTEGER)");
for(const [i,mb] of declarations.entries()){
 if(!declare(process.env,mb))throw Error("Declaration refused");
 db.query("INSERT INTO demand VALUES (?)").run(mb);
 const {maximum}=db.query("SELECT max(mb) AS maximum FROM demand").get() as {maximum:number};
 if(Number(readFileSync(sidecar,"utf8"))!==maximum||maximum!==maximumAfterEach[i])throw Error("Declaration maximum diverged");
}
for(const mb of invalid)if(declare(process.env,mb))throw Error("Invalid demand accepted");
const missing="missing_grant_123";
if(declare({...process.env,SEMIO_HOST_CAPACITY_GRANT:missing},2048)||existsSync(join(gate,"grants",missing+suffix)))throw Error("An absent grant published a demand");
const concurrent=[2048,1536,4096,3072,8192,6144];
const children=concurrent.map(mb=>Bun.spawn([process.execPath,import.meta.path,entry,fixture,suffix,"worker",String(mb)],{env:process.env,stdout:"inherit",stderr:"inherit"}));
if((await Promise.all(children.map(child=>child.exited))).some(exit=>exit!==0))throw Error("Concurrent declaration refused");
const maximum=Number(readFileSync(sidecar,"utf8"));
if(maximum!==Math.max(...concurrent))throw Error("Concurrent peak was lost");
const phaseFixture=JSON.parse(readFileSync(join(fixture,"..","phase-marks.json"),"utf8"));
const schema=JSON.parse(readFileSync(join(entry,"..","..","🧬️schema","🔣️.json"),"utf8")).definitions.Protocol.const;
const phaseFile=join(gate,"grants",grant+schema.phasesSuffix);
db.exec("CREATE TABLE marks(phase TEXT, at_ms INTEGER)");
for(const [phase,at] of phaseFixture.marks){
 if(!mark(process.env,phase,()=>at))throw Error("Live grant phase refused");
 db.query("INSERT INTO marks VALUES (?,?)").run(phase,at);
}
const expected=db.query("SELECT phase || ' ' || at_ms AS line FROM marks ORDER BY rowid").all().map(row=>row.line+"\n").join("");
if(readFileSync(phaseFile,"utf8")!==expected)throw Error("Phase order diverged from SQLite");
for(const [phase,at] of phaseFixture.invalid)if(mark(process.env,phase,()=>at))throw Error("Invalid grant phase accepted");
if(mark({...process.env,[schema.marksEnvironment]:"off"},"execution",()=>200))throw Error("Disabled phase accepted");
if(mark({...process.env,[schema.grantEnvironment]:missing},"execution",()=>200))throw Error("Absent grant phase accepted");
const stamps=[1001,1002,1003,1004,1005,1006];
const reporters=stamps.map(at=>Bun.spawn([process.execPath,import.meta.path,entry,fixture,suffix,"phase",String(at)],{env:process.env,stdout:"inherit",stderr:"inherit"}));
if((await Promise.all(reporters.map(child=>child.exited))).some(exit=>exit!==0))throw Error("Concurrent phase refused");
const lines=readFileSync(phaseFile,"utf8");
if(!lines.startsWith(expected)||lines.slice(expected.length).trimEnd().split("\n").sort().join("\n")!==stamps.map(at=>"execution "+at).join("\n"))throw Error("Concurrent phase lost");
console.log(JSON.stringify({grant,maximum,phaseRecords:phaseFixture.marks.length+stamps.length,scheduled:!!process.env.SEMIO_SCHEDULED_JOB}));
