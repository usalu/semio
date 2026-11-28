import sys,os
sys.path.insert(0,os.path.dirname(__file__))
from lib import *
B=LIB+"🏗️build/"
T=B+"🔬️test-file/"
S="stage-1"
R=T+"🌐️remote/🟦️.ts"
edit(S,R,'import {validateTestFileDocumentV1,type TestFileResultV1} from "../🟦️.ts";','import {testFileNeedV1,validateTestFileDocumentV1,type TestFileResultV1} from "../🟦️.ts";')
edit(S,R,'''  let outcome;
  try{''','''  const declared=testFileNeedV1(file),needs=declared===undefined?undefined:{...declared.managed===undefined?{}:{managed:declared.managed},...declared.system===undefined?{}:{system:declared.system},...declared.conditions===undefined?{}:{conditions:declared.conditions}};
  let outcome;
  try{''')
edit(S,R,'signal:controller.signal,claim,','signal:controller.signal,claim,...needs===undefined?{}:{needs},')
edit(S,R,'''  if(outcome.kind==="local")return outcome.reason==="cancelled"''','''  if(outcome.kind==="unmet")return{kind:"local",reason:"no-capable-worker",detail:outcome.detail,attempted:true};
  if(outcome.kind==="local")return outcome.reason==="cancelled"''')
N=T+"🏃️run/🟦️.ts"
edit(S,N,'import {readTestFileTablesV1,','import {ensureTestFileNeedsV1,type TestFileNeedsPortsV1} from "../🧰️needs/🟦️.ts";\nimport {readTestFileTablesV1,testFileNeedV1,testFileUnmetTextV1,')
edit(S,N,'ensureWarden?:()=>void;remote?:TestFileRemoteV1}>;','ensureWarden?:()=>void;remote?:TestFileRemoteV1;needs?:TestFileNeedsPortsV1}>;')
edit(S,N,'''  const remoted=new Map<string,"ran"|"local">(),''','''  const localBecause=new Map<string,string>(),needed=new Map<string,ReturnType<typeof ensureTestFileNeedsV1>>(),remoted=new Map<string,"ran"|"local">(),''')
edit(S,N,'''    else if(outcome.attempted)notice(testFileTextV1(options.language,"run.remote-local",{file:route.file,reason:outcome.reason+(outcome.detail===""?"":": "+outcome.detail.slice(0,rules.limits.errorCharacters))}));
   }''','''    else if(outcome.attempted)notice(testFileTextV1(options.language,"run.remote-local",{file:route.file,reason:outcome.reason+(outcome.detail===""?"":": "+outcome.detail.slice(0,rules.limits.errorCharacters))}));
    if(outcome.attempted)localBecause.set(route.file,outcome.reason+(outcome.detail===""?"":": "+outcome.detail.slice(0,rules.limits.errorCharacters)));
   }
   const need=testFileNeedV1(route.file,rules);
   if(need!==undefined){
    if(!needed.has(route.file))needed.set(route.file,(async()=>ensureTestFileNeedsV1(need,ports.needs??(await(await import("../🧰️needs/🟦️.ts")).localTestFileNeedsPortsV1(root,process.env)),new AbortController().signal,rules))());
    const checked=await needed.get(route.file)!;
    if(checked.provisioned.length>0&&!localBecause.has(route.file+"\\0provisioned")){localBecause.set(route.file+"\\0provisioned","");notice(testFileTextV1(options.language,"run.provisioned",{file:route.file,tools:checked.provisioned.join(", ")}));}
    if(!checked.met){
     const missing=testFileUnmetTextV1(options.language,checked.unmet);
     notice(testFileTextV1(options.language,"run.not-verified",{file:route.file,missing}));
     rows.push({...identity,status:"skipped",seconds:0,error:missing,unverified:checked.unmet});
     continue;
    }
   }''')
edit(S,N,' return testFileResultV1(rows,seconds(started),options.bail);',' return testFileResultV1(rows.map(row=>row.ranOn===undefined&&row.status!=="skipped"&&localBecause.get(row.file)!==undefined?{...row,ranHere:localBecause.get(row.file)!}:row),seconds(started),options.bail);')
Z=T+"🧰️needs/🟦️.ts"
edit(S,Z,'''/** 📍️ Reads a JSON document''','''/** 🏠️ The needs ports of this machine with its own `repo` binary (the one of the account, as the worker finds it). */
export async function localTestFileNeedsPortsV1(root:string,environment:Readonly<Record<string,string|undefined>>):Promise<TestFileNeedsPortsV1>{
 const ready=await import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts");
 return machineTestFileNeedsPortsV1({root,repo:ready.readyRepoBinaryV1(homedir(),environment),environment});
}

/** 📍️ Reads a JSON document''')
edit(S,Z,'import {tmpdir} from "node:os";','import {homedir,tmpdir} from "node:os";')
