import sys
p=sys.argv[1]
s=open(p,encoding="utf8").read()
def rep(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:60])
    s=s.replace(a,b)
rep('''export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"skipped";seconds:number;detail:readonly string[]}>;''',
'''export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"skipped";seconds:number;detail:readonly string[];unverified?:readonly string[]}>;''')
rep('''export type LandTestOutcomeV1=Readonly<{passed:boolean;lines:readonly string[];failures?:readonly LandTestFailureV1[]}>;''',
'''/** 🙈️ A test file that was not verified: its declared needs are unmet on this machine (`missing` says which), so it neither passed nor failed. */
export type LandUnverifiedV1=Readonly<{file:string;missing:string}>;
/** ⏱️ A test file that did not finish inside the declared bound; `holder` is the last wait line it printed (who it was waiting behind). */
export type LandExpiredV1=Readonly<{file:string;holder:string}>;
export type LandTestOutcomeV1=Readonly<{passed:boolean;lines:readonly string[];failures?:readonly LandTestFailureV1[];unverified?:readonly LandUnverifiedV1[];expired?:readonly LandExpiredV1[]}>;''')
rep('''/** ⚙️ The default test run (a file whose declared needs this machine cannot meet is reported as not verified with the missing needs in the lines of the gate, and neither passes silently nor refuses the landing): `repo test-file --json` over the files, in the overlay, with the checkout-test offload switched off (a worker would run the live copy of the files, not the overlay). */
export const landTestsV1:NonNullable<LandGatePortsV1["tests"]>=async request=>{
 const {runTestFileCliV1}=await import("../../🔬️test-file/⌨️command/🟦️.ts"),policy=readLandPolicyV1(),real=realpathSync(request.overlay),out:string[]=[];
 const name=MACHINE_STATE_PROTOCOL_V1.environment,saved=process.env[name];
 if(request.state!==undefined)process.env[name]=request.state;
 let code:number;
 try{code=await runTestFileCliV1(real,["--json","--",...request.files],{...process.env,...policy.gates.offloadEnvironment},line=>out.push(line),{directory:real});}
 finally{if(saved===undefined)delete process.env[name];else process.env[name]=saved;}
 const lines:string[]=[],failures:LandTestFailureV1[]=[];
 try{
  const result=JSON.parse(out.join("\\n")) as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[]}[]};
  for(const row of result.files)if(row.unverified!==undefined)lines.push(row.file+": "+row.status+" "+(row.error??""));
  else if(row.status!=="passed"){
   const output=(row.error??"")+"\\n"+(row.tail??""),detail=row.status+" "+output.split("\\n").filter(Boolean).slice(-6).join(" | ");
   lines.push(row.file+": "+detail);
   failures.push({file:row.file,names:landFailedTestNamesV1(output),detail,bound:policy.gates.workspaceBound.some(marker=>output.includes(marker))});
  }
 }catch{lines.push(...out.slice(-6));}
 return {passed:code===0&&failures.length===0,lines,failures};
};
''','''/** 🧾️ Reads the output of `repo test-file --json`: a file with unmet declared needs is not verified (neither passed nor failed), any other file that did not pass is a failure with the names of its failing tests, `bound` when its output names a live workspace binding; an output that is not the result document is shown by its last lines. */
export function landTestRowsV1(output:readonly string[],bound:readonly string[]):Readonly<{lines:readonly string[];failures:readonly LandTestFailureV1[];unverified:readonly LandUnverifiedV1[]}>{
 const lines:string[]=[],failures:LandTestFailureV1[]=[],unverified:LandUnverifiedV1[]=[];
 try{
  const result=JSON.parse(output.join("\\n")) as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[]}[]};
  for(const row of result.files)if(row.unverified!==undefined)unverified.push({file:row.file,missing:row.error??""});
  else if(row.status!=="passed"){
   const text=(row.error??"")+"\\n"+(row.tail??""),detail=row.status+" "+text.split("\\n").filter(Boolean).slice(-6).join(" | ");
   lines.push(row.file+": "+detail);
   failures.push({file:row.file,names:landFailedTestNamesV1(text),detail,bound:bound.some(marker=>text.includes(marker))});
  }
 }catch{lines.push(...output.slice(-6));}
 return {lines,failures,unverified};
}

/** 👂️ Remembers the lines written to stderr that name a wait (the policy's holder markers) until released; the last one tells who a stopped test file was waiting behind. */
export function landTapWaitsV1(markers:readonly string[]):Readonly<{last:()=>string;release:()=>void}>{
 const original=process.stderr.write.bind(process.stderr),seen:string[]=[];
 process.stderr.write=((chunk:string|Uint8Array,...rest:unknown[])=>{
  for(const line of String(chunk).split("\\n"))if(markers.some(marker=>line.includes(marker)))seen.push(line.trim());
  return (original as (...values:unknown[])=>boolean)(chunk,...rest);
 }) as typeof process.stderr.write;
 return {last:()=>seen.at(-1)??"",release:()=>{process.stderr.write=original;}};
}

/** 🔌️ The seams of the default test run; tests replace the command and the bound. */
export type LandTestSeamsV1=Readonly<{run?:typeof import("../../🔬️test-file/⌨️command/🟦️.ts").runTestFileCliV1;budgetMs?:number}>;

/** ⚙️ The default test run: `repo test-file --json` per file, in the overlay, with the checkout-test offload switched off (a worker would run the live copy of the files, not the overlay). Each file has the declared bound (`gates.testBudgetMs`) and is stopped at it with the last wait it printed named, so a file that cannot get its grant never waits out the timeout of the runner; a file whose declared needs this machine cannot meet is reported as not verified with the missing needs, and neither passes silently nor refuses the landing. */
export async function landTestFilesV1(request:Readonly<{overlay:string;files:readonly string[];state?:string;signal?:AbortSignal}>,seams:LandTestSeamsV1={}):Promise<LandTestOutcomeV1>{
 const run=seams.run??(await import("../../🔬️test-file/⌨️command/🟦️.ts")).runTestFileCliV1,policy=readLandPolicyV1(),real=realpathSync(request.overlay),budget=seams.budgetMs??policy.gates.testBudgetMs;
 const name=MACHINE_STATE_PROTOCOL_V1.environment,saved=process.env[name];
 if(request.state!==undefined)process.env[name]=request.state;
 const lines:string[]=[],failures:LandTestFailureV1[]=[],unverified:LandUnverifiedV1[]=[],expired:LandExpiredV1[]=[];let red=false;
 try{
  for(const file of request.files){
   if(request.signal?.aborted)break;
   const out:string[]=[],tap=landTapWaitsV1(policy.gates.holderMarkers);let handle:ReturnType<typeof setTimeout>|undefined;
   try{
    const bound=new Promise<"expired">(accept=>{handle=setTimeout(()=>accept("expired"),budget);});
    const code=await Promise.race([run(real,["--json","--",file],{...process.env,...policy.gates.offloadEnvironment},line=>out.push(line),{directory:real}),bound]);
    if(code==="expired"){expired.push({file,holder:tap.last()});continue;}
    if(code!==0)red=true;
   }finally{clearTimeout(handle);tap.release();}
   const rows=landTestRowsV1(out,policy.gates.workspaceBound);
   lines.push(...rows.lines);failures.push(...rows.failures);unverified.push(...rows.unverified);
  }
 }finally{if(saved===undefined)delete process.env[name];else process.env[name]=saved;}
 return {passed:!red&&failures.length===0&&expired.length===0,lines,failures,unverified,expired};
}

/** ⚙️ The default test run of the gates: the files one by one, each inside its bound (see `landTestFilesV1`). */
export const landTestsV1:NonNullable<LandGatePortsV1["tests"]>=request=>landTestFilesV1(request);
''')
open(p,"w",encoding="utf8").write(s)
s=open(p,encoding="utf8").read()
a=s.index(' const judge=async(outcome:LandTestOutcomeV1)')
b=s.index(' const state=join(realpathSync(input.root)')
new=''' const judge=async(outcome:LandTestOutcomeV1):Promise<LandTestOutcomeV1>=>{
  const unverified=outcome.unverified??[],expired=outcome.expired??[],shown=[...unverified.map(row=>text("tests.not-verified",{file:row.file,missing:row.missing})),...expired.map(row=>text("tests.expired",{file:row.file,seconds:Math.round(limits.gates.testBudgetMs/1000),holder:row.holder||"-"}))];
  if(outcome.failures===undefined)return {...outcome,lines:[...shown,...outcome.lines]};
  const bound=outcome.failures.filter(row=>row.bound===true&&existsSync(join(input.root,row.file))&&ports.deferred!==undefined),fresh=outcome.failures.filter(row=>!bound.includes(row));
  for(const row of bound)ports.deferred!.push(row.file);
  const named=(row:LandTestFailureV1)=>row.names.length?text("tests.failed",{file:row.file,count:row.names.length,names:row.names.join("; ")}):text("tests.crashed",{file:row.file,detail:row.detail});
  return {passed:fresh.length===0&&expired.length===0&&(outcome.passed||bound.length>0),lines:[...shown,...bound.map(row=>text("tests.deferred",{file:row.file})),...fresh.map(named)],failures:fresh,unverified,expired};
 };
 const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;lines:readonly string[];unverified?:readonly LandUnverifiedV1[]}>):Promise<void>=>{
  if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
  if(skip!==undefined){rows.push({id,status:"skipped",seconds:0,detail:[text(skip)]});notice(text("gate.skipped",{gate:id,reason:text(skip)}));return;}
  notice(text("progress.gate",{gate:id}));
  const begin=now();let outcome:{passed:boolean;lines:readonly string[];unverified?:readonly LandUnverifiedV1[]};
  try{outcome=await work();}catch(error){if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");outcome={passed:false,lines:[String((error as Error).message??error)]};}
  const seconds=Math.round((now()-begin)/10)/100,files=outcome.unverified?.map(row=>row.file)??[];
  rows.push({id,status:outcome.passed?"passed":"failed",seconds,detail:cut(outcome.lines),...files.length?{unverified:files}:{}});
  notice(text(outcome.passed?"gate.passed":"gate.failed",{gate:id,seconds}));
 };
'''
s=s[:a]+new+s[b:]
open(p,"w",encoding="utf8").write(s)
