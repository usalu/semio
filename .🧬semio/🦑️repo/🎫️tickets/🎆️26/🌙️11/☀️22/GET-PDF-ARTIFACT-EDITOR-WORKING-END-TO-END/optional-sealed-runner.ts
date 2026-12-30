import {join} from "node:path";
import {lstat,mkdir,readFile,realpath,writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {readStaticRelease} from "./static-release-authority.mjs";
import {optionalPlan,readCase,readRegular,sameIdentity} from "./optional-sealed-runner-plan.mjs";
const root=import.meta.dir,generated=join(root,"🗑️generated"),index=JSON.parse(await readFile(join(root,"optional-sealed-index.json"),"utf8"));
const plan=optionalPlan(process.argv.slice(2),index);
if(plan.action==="plan"){console.log(JSON.stringify({...plan,note:"plan only; release not verified"},null,2));process.exit(0)}
if(!(await lstat(generated)).isDirectory()||await realpath(generated)!==generated)throw Error("generated root must be physical");
const paths={site:join(generated,plan.site),capture:join(generated,plan.release+".json"),proof:join(generated,plan.release+"-coreproof.json"),seal:join(generated,plan.release+"-site-seal.json")};
if(!(await lstat(paths.site)).isDirectory()||await realpath(paths.site)!==paths.site)throw Error("site must be physical");
const hash=(data:Buffer)=>createHash("sha256").update(data).digest("hex"),inputs=async()=>Object.fromEntries(await Promise.all((["capture","proof","seal"] as const).map(async k=>[k,hash(await readRegular(paths[k],16777216))]))),same=(a:any,b:any)=>JSON.stringify(a)===JSON.stringify(b);
const originalInputs=await inputs(),identity=await readStaticRelease(paths);
if(!same(await inputs(),originalInputs))throw Error("release receipts changed during admission");
async function checkRelease(){if(!same(await inputs(),originalInputs))throw Error("release receipts changed");const current=await readStaticRelease(paths);if(!sameIdentity(current,identity)||!same(current.component,identity.component)||!same(await inputs(),originalInputs))throw Error("release changed");}
const summaryDir=join(generated,plan.run+"-summary"),parse=async(path:string)=>JSON.parse((await readRegular(path,16777216)).toString());
if(plan.action==="verify"){
 if(!(await lstat(summaryDir)).isDirectory()||await realpath(summaryDir)!==summaryDir)throw Error("summary must be physical");
 const stored=await parse(join(summaryDir,"plan.json")),report=await parse(join(summaryDir,"summary.json"));
 if(stored.plan?.action!=="execute"||stored.plan.release!==plan.release||stored.plan.site!==plan.site||stored.plan.run!==plan.run||!same(stored.plan.cases,plan.cases)||!same(stored.inputs,originalInputs)||!sameIdentity(stored.identity,identity)||!same(stored.identity.component,identity.component)||report.schema!=="semio.pdf.optional-sealed-run/v1"||report.release!==plan.release||report.site!==plan.site||!same(report.inputs,originalInputs)||!sameIdentity(report.identity,identity)||!same(report.identity.component,identity.component)||!Array.isArray(report.results)||!Array.isArray(report.notRun)||report.results.length+report.notRun.length!==plan.cases.length||report.releaseGate!==false)throw Error("summary provenance mismatch");
 for(const [i,r] of report.results.entries()){const c=plan.cases[i];if(r.id!==c.id||r.run!==c.run||!same(await parse(join(summaryDir,"case-"+String(i).padStart(2,"0")+".json")),r))throw Error("case identity mismatch");const current=await readCase(generated,c,identity,paths.site,r.exitCode);for(const [k,v] of Object.entries(current))if(!same(r[k],v))throw Error("case evidence changed");}
 if(!same(report.notRun,plan.cases.slice(report.results.length).map((c:any)=>c.id)))throw Error("not-run mismatch");
 const status=report.fatal||report.notRun.length||report.results.some((r:any)=>r.status==="failed")?"failed":report.results.some((r:any)=>r.status==="inconclusive")?"inconclusive":"passed";if(report.status!==status)throw Error("summary status mismatch");await checkRelease();console.log(JSON.stringify({verified:true,status,release:plan.release,site:plan.site,results:report.results},null,2));process.exit(status==="passed"?0:1);
}
for(const c of plan.cases){const file=join(root,c.script);if(!(await lstat(file)).isFile()||await realpath(file)!==file)throw Error("wrapper must be physical");try{await lstat(join(generated,c.run));throw Error("case output already exists: "+c.run)}catch(e:any){if(e.code!=="ENOENT")throw e}}
await mkdir(summaryDir,{recursive:false});const startedAt=new Date().toISOString(),results:any[]=[];
await writeFile(join(summaryDir,"plan.json"),JSON.stringify({plan,identity,inputs:originalInputs,startedAt},null,2)+"\n",{flag:"wx"});
let fatal="";
for(const [i,c] of plan.cases.entries()){
 const started=new Date().toISOString();let exitCode:number|null=null,detail:any;
 try{await checkRelease();const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(root,c.script),paths.site,paths.seal,c.run],{stdout:"inherit",stderr:"inherit",stdin:"ignore"});exitCode=await child.exited;await checkRelease();detail=await readCase(generated,c,identity,paths.site,exitCode)}catch(e){detail={status:"failed",reason:String(e).slice(0,500)};try{await checkRelease()}catch(problem){fatal=String(problem).slice(0,500)}}
 const result={id:c.id,run:c.run,startedAt:started,finishedAt:new Date().toISOString(),exitCode,...detail};results.push(result);await writeFile(join(summaryDir,"case-"+String(i).padStart(2,"0")+".json"),JSON.stringify(result,null,2)+"\n",{flag:"wx"});console.log(JSON.stringify(result));if(fatal)break;
}
try{await checkRelease()}catch(e){fatal=String(e).slice(0,500)}
const status=fatal||results.some(r=>r.status==="failed")?"failed":results.some(r=>r.status==="inconclusive")?"inconclusive":"passed";
const result={schema:"semio.pdf.optional-sealed-run/v1",release:plan.release,site:plan.site,identity,inputs:originalInputs,startedAt,finishedAt:new Date().toISOString(),status,fatal,results,notRun:plan.cases.slice(results.length).map(c=>c.id),releaseGate:false};
await writeFile(join(summaryDir,"summary.json"),JSON.stringify(result,null,2)+"\n",{flag:"wx"});process.exitCode=status==="passed"?0:1;
