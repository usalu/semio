/** 🤝️ Contract: `repo land` merges a stale file by default, resolves a conflict only where one side added lines beside the lines the other changed, and names an original missing from the stage before anything is built; the verdicts are those of an independent Python oracle.
 * @see ../../🟦️.ts
 * @see ../../🧭️flow/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,isAbsolute,join,resolve} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landBaseProblemsV1,landChangesetV1,landHashV1,landMergeGitV1,landRebaseV1,landCheckoutV1,landRecordRollbackV1,validateLandDocumentV1,type LandPolicyV1} from "../../🟦️.ts";
import {landBatchV1} from "../../🧺️batch/🟦️.ts";
import {renderLandResultV1} from "../../⌨️command/🟦️.ts";
import {landProblemLinesV1,landRunV1,landSettleBasesV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";
import {landTextV1} from "../../📖️texts/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Case=Readonly<{name:string;path:string;base:string;ours:string;theirs:string;original:"present"|"missing"|"wrong";asked?:boolean;verdict:"merged"|"beside"|"conflict"|"original";content?:string}>;
const cases=fixture.cases as readonly Case[];
const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}]} as unknown as LandPolicyV1;
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-beside-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const staged=(directory:string,files:readonly Case[])=>{
 const root=join(directory,"live"),stage=join(directory,"stage"),bases:Record<string,string>={};
 for(const row of files){
  const sha=landHashV1(new TextEncoder().encode(row.base));bases[row.path]=sha;
  write(join(root,row.path),row.theirs);write(join(stage,"tree",row.path),row.ours);
  if(row.original!=="missing")write(join(stage,"base",sha),row.original==="wrong"?row.base+"other\n":row.base);
 }
 write(join(stage,"stage.json"),JSON.stringify({version:1,id:"s1",lane:"T1",title:"t",bases,deletes:[]}));
 return {root,stage};
};

test("merging is the default, --no-rebase switches it off and --rebase is no option",()=>{
 expect(landArgumentsV1(["dir"]).rebase).toBe(true);
 expect(landArgumentsV1(["--no-rebase","dir"]).rebase).toBe(false);
 expect(()=>landArgumentsV1(["--rebase","dir"])).toThrow();
});

test("every case of the fixture is judged as the Python oracle judges it",()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.content===undefined?{verdict:row.verdict}:{verdict:row.verdict,content:row.content}));
});

for(const row of cases)test(row.name,scratch(directory=>{
 const env=staged(directory,[row]),notices:string[]=[];
 const settled=landSettleBasesV1(env.root,env.stage,landChangesetV1(env.stage,limits),true,landMergeGitV1,line=>notices.push(line),"en",new Map(),{asked:row.asked===true,keep:join(directory,"kept")});
 if(row.verdict==="merged"||row.verdict==="beside"){
  expect(settled.problems,notices.join("\n")).toEqual([]);
  expect(new TextDecoder().decode(settled.changeset.bytes.get(row.path))).toBe(row.content!);
  expect(notices).toEqual([landTextV1("en",row.verdict==="beside"?"rebase.beside":"rebase.merged",{path:row.path})]);
  return;
 }
 expect(settled.problems.map(problem=>problem.kind)).toEqual([row.verdict==="original"?"original":"stale"]);
 if(row.verdict==="conflict"){
  const texts=settled.problems[0]!.texts!;
  expect([texts.stage,texts.live,texts.base].filter(isAbsolute).length).toBe(3);
  expect([texts.stage,texts.live,texts.base].map(file=>readFileSync(file,"utf8"))).toEqual([row.ours,row.theirs,row.base]);
  return;
 }
 const sha=settled.problems[0]!.base!;
 expect(landProblemLinesV1(settled.problems,"en")).toEqual([`The original of ${row.path} is missing in the stage: base/${sha}`]);
 expect(landProblemLinesV1(settled.problems,"de")[0]).toContain("base/"+sha);
}));

test("a landing names every missing original before the overlay is built, and with --no-rebase only the stale bases",scratch(async directory=>{
 const row=cases.find(candidate=>candidate.original==="missing")!,env=staged(directory,[{...row,path:"lib/a.txt"},{...row,path:"lib/b.txt",base:"b\n",theirs:"b\n"}]),notices:string[]=[];
 mkdirSync(join(env.root,"locks"),{recursive:true});
 const local={...limits,locks:{...limits.locks,root:"locks"}} as LandPolicyV1;
 const run=(flags:readonly string[])=>landRunV1(env.root,{mode:"check",directory:env.stage,options:{...landArgumentsV1([...flags,"x"]),lane:"T1"},language:"en",environment:{}},{running:async()=>[],notice:line=>notices.push(line),cacheDirectory:join(directory,"cache")},local);
 const refused=await run([]);
 expect(refused.status).toBe("refused");
 expect(refused.reason!.split("\n").map(line=>line.split(": base/")[0])).toEqual(["The original of lib/a.txt is missing in the stage","The original of lib/b.txt is missing in the stage"]);
 expect(notices.filter(line=>line.includes("overlay"))).toEqual([]);
 const off=await run(["--no-rebase"]);
 expect(off.reason).toBe(landTextV1("en","base.stale",{path:"lib/a.txt"}));
}));

test("a file that moves again after a merge merges from the live bytes of the first merge",scratch(directory=>{
 const env=staged(directory,[{...cases[0]!,path:"lib/a.txt",base:"a\nb\nc\nd\ne\nf\ng\n",ours:"A\nb\nc\nd\ne\nf\ng\n",theirs:"a\nb\nc\nD\ne\nf\ng\n",original:"present"}]);
 const merge=(changeset:ReturnType<typeof landChangesetV1>)=>landRebaseV1(env.root,env.stage,changeset,landBaseProblemsV1(env.root,changeset));
 const first=merge(landChangesetV1(env.stage,limits));
 writeFileSync(join(env.root,"lib/a.txt"),"a\nb\nc\nD\ne\nf\nG\n");
 const second=merge(first.changeset);
 expect(second.remaining).toEqual([]);
 expect(new TextDecoder().decode(second.changeset.bytes.get("lib/a.txt"))).toBe("A\nb\nc\nD\ne\nf\nG\n");
}));

test("--resolve-added-lines is how a person asks for the resolution, and it is off by default",()=>{
 expect(landArgumentsV1(["dir"]).resolveAddedLines).toBe(false);
 expect(landArgumentsV1(["--resolve-added-lines","dir"]).resolveAddedLines).toBe(true);
});

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const NOW=new Date(2026,10,27,12,3,0).getTime(),FIRST="import {b} from \"./b.ts\";\nexport const a=b;\n\n\n\nexport const z=1;\n",MINE=FIRST.replace("a=b;","a=b+1;"),PEER=FIRST.replace("z=1","z=2");
const mini=(directory:string,names:readonly string[]=["stage"])=>{
 const root=join(directory,"live"),cache=join(directory,"cache");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(join(root,"tsconfig.json"),JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(join(root,"package.json"),"{}");write(join(root,"landings.md"),"# landings\n");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 const local={...limits,locks:{...limits.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...limits.landings,file:"../landings.md"},overlay:{...limits.overlay,roots:["lib"],rustRoots:[],links:["node_modules"],inputs:[],mirrors:{}},gates:{...limits.gates,affected:false}} as unknown as LandPolicyV1;
 write(join(root,"lib/a.ts"),FIRST);write(join(root,"lib/b.ts"),"export const b=1;\n");write(join(root,"lib/c.ts"),"export const c=1;\n");
 const stages=names.map((name,index)=>{const stage=join(directory,name),path=index?"lib/c.ts":"lib/a.ts";landCheckoutV1(root,stage,[path],{lane:"T1",title:name},root,local);write(join(stage,"tree",path),index?"import {b} from \"./b.ts\";\nexport const c=b;\n":MINE);return stage;});
 return{root,cache,limits:local,stages};
};
const green=async()=>({passed:true,lines:[] as string[]});
const ports=(cache:string,typecheck:()=>void=()=>{}):LandFlowPortsV1=>({running:async()=>[],bench:green,typecheck:async()=>{typecheck();return green();},tests:green,rust:green,cacheDirectory:cache,now:()=>NOW,notice:()=>{}});
const request=(directory:string,flags:readonly string[]=[])=>({mode:"land" as const,directory,options:{...landArgumentsV1([...flags,"x"]),lane:"T1",wave:"Wave T",outage:true},language:"en" as const,environment:{} as NodeJS.ProcessEnv});

test("a conflict refuses the landing and names the three texts in the lines and in the JSON result",scratch(async directory=>{
 const env=mini(directory),theirs=FIRST.replace("a=b;","a=b+7;");
 writeFileSync(join(env.root,"lib/a.ts"),theirs);
 const result=await landRunV1(env.root,request(env.stages[0]!),ports(env.cache),env.limits);
 expect([result.status,result.conflicts!.map(row=>row.path)]).toEqual(["refused",["lib/a.ts"]]);
 const [found]=result.conflicts!;
 expect([found!.stage,found!.live,found!.base].map(file=>readFileSync(file,"utf8"))).toEqual([MINE,theirs,FIRST]);
 for(const file of [found!.stage,found!.live,found!.base])expect(result.reason!.split("\n").some(line=>line.endsWith(": "+file)),file).toBe(true);
 expect(validateLandDocumentV1("Result",result)).toEqual([]);
 expect(readFileSync(join(env.root,"lib/a.ts"),"utf8")).toBe(theirs);
}));

for(const [label,record,from] of [["the landing record of the program",(env:ReturnType<typeof mini>)=>{const before=readFileSync(join(env.root,"lib/a.ts"));writeFileSync(join(env.root,"lib/a.ts"),FIRST);landRecordRollbackV1(env.root,{stage:{version:1,id:"peer-stage",lane:"T2",title:"peer",bases:{},deletes:[]},entries:[{path:"lib/a.ts",op:"write",base:landHashV1(new TextEncoder().encode(FIRST)),after:landHashV1(before),area:"derive"}],bytes:new Map()},env.cache,NOW-60_000);writeFileSync(join(env.root,"lib/a.ts"),before);},"peer-stage"],
 ["the record of the landing script",(env:ReturnType<typeof mini>)=>{write(join(env.root,".cache/f/landed-recent.json"),JSON.stringify({"lib/a.ts":{at:Date.now()/1000+1,stage:"hand-stage"}}));},"hand-stage"],
 ["no record, an older one and an unreadable file",(env:ReturnType<typeof mini>)=>{write(join(env.root,".cache/f/landed-recent.json"),"{broken");},null],
 ["a record older than the last change of the file",(env:ReturnType<typeof mini>)=>{write(join(env.root,".cache/f/landed-recent.json"),JSON.stringify({"lib/a.ts":{at:Date.now()/1000-600,stage:"old-stage"}}));utimesSync(join(env.root,"lib/a.ts"),new Date(),new Date());},null]] as const)test(`after a landing the merged file stands in the last lines with the time and the landing, told by ${label}`,scratch(async directory=>{
 const env=mini(directory);
 writeFileSync(join(env.root,"lib/a.ts"),PEER);record(env);
 const result=await landRunV1(env.root,request(env.stages[0]!),ports(env.cache),env.limits);
 expect(result.status,String(result.reason)).toBe("landed");
 expect(result.merged!.map(row=>[row.path,row.from===null?null:row.from.includes(from??"\u0000")])).toEqual([["lib/a.ts",from===null?null:true]]);
 expect(Number.isFinite(Date.parse(result.merged![0]!.at))).toBe(true);
 for(const language of ["en","de"] as const)expect(renderLandResultV1(result,language).split("\n").at(-1)).toContain("lib/a.ts");
 expect(renderLandResultV1(result,"en").split("\n").at(-1)).toContain(from??"unknown");
 expect(validateLandDocumentV1("Result",result)).toEqual([]);
}));

test("a file the gates read that keeps changing is named in the last line, in the JSON result and in the record of the landing, the neighbours of the landed files first; without a change there is none",scratch(async directory=>{
 for(const moving of [true,false]){
  const env=mini(join(directory,String(moving)));let turn=1;
  const result=await landRunV1(env.root,request(env.stages[0]!),ports(env.cache,()=>{if(moving)writeFileSync(join(env.root,"lib/b.ts"),"export const b="+(++turn)+";\n");}),env.limits);
  expect(result.status,String(result.reason)).toBe("landed");
  expect(result.drifted).toEqual(moving?{count:1,paths:["lib/b.ts"]}:undefined);
  const record=readFileSync(join(env.root,"landings.md"),"utf8");
  for(const language of ["en","de"] as const)expect(renderLandResultV1(result,language).includes("lib/b.ts"),language).toBe(moving);
  expect(record.includes(landTextV1("en","totals.drifted",{count:1,paths:"lib/b.ts"}))).toBe(moving);
  expect(validateLandDocumentV1("Result",result)).toEqual([]);
 }
}),60_000);

test("a batch finds out the same before it applies",scratch(async directory=>{
 const env=mini(directory,["first","second"]);let turn=1;
 const result=await landBatchV1(env.root,{directories:env.stages,template:{options:request("").options,language:"en",environment:{}}},ports(env.cache,()=>{writeFileSync(join(env.root,"lib/b.ts"),"export const b="+(++turn)+";\n");}),env.limits);
 expect([...result.landed].sort(),String(result.reason)).toEqual(["first","second"]);
 expect(result.results.map(row=>row.drifted)).toEqual([{count:1,paths:["lib/b.ts"]},{count:1,paths:["lib/b.ts"]}]);
 expect(readFileSync(join(env.root,"landings.md"),"utf8")).toContain("lib/b.ts");
}),60_000);
