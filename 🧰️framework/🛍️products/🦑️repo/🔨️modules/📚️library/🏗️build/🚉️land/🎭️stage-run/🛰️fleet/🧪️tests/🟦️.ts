/** 🧪️ `repo stage test` on workers: what a worker answered counts, what it did not runs here, and without a rest no overlay is prepared. */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {stageFleetVerdictV1} from "../🟦️.ts";
import {STAGE_RUN_PROTOCOL_V1,stageTestV1} from "../../🟦️.ts";
import {landHashV1,readLandPolicyV1,landChangesetV1} from "../../../🟦️.ts";
import {stagedTextDigestV1} from "../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧾️text/🟦️.ts";
import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../../../🛰️remote/🟦️.ts";
import {landNothingShownV1,landSumCountsV1} from "../../../🔬️gates/🟦️.ts";
import {runStageCliV1} from "../../⌨️command/🟦️.ts";
import resultSchema from "../../🧬️schema/🧪️test-result/🔣️.json" with {type:"json"};
import shared from "../../📖️texts/🔣️.json" with {type:"json"};
import counted from "../../📖️texts/🔢️counts/🔣️.json" with {type:"json"};

const FILES=["🧰️framework/m/🧪️tests/a.ts","🧰️framework/m/🧪️tests/b.ts","🧰️framework/m/🧪️tests/c.ts"] as const;
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
type Answer="passed"|"skipped"|"failed"|"open"|"not-verified"|"expired"|"no-machine"|"unreachable"|"fault"|"silent";
const answerOf=(file:string,kind:Exclude<Answer,"fault"|"silent">):LandRemoteOutcomeV1=>{
 const fields={worker:"g1-m99",seconds:1.5,passed:kind==="passed"||kind==="skipped",counts:{passed:kind==="passed"?3:0,failed:kind==="failed"?1:0,skipped:kind==="skipped"?2:1},lines:["line of "+file],...kind==="failed"?{failures:[{file,names:["case"],detail:"red"}]}:{},...kind==="not-verified"?{notVerified:[{file,missing:"tool"}]}:{},...kind==="expired"?{expired:[{file,holder:"busy"}]}:{}};
 return kind==="no-machine"?{kind:"unavailable",reason:"no-idle-machine",detail:"",submitted:true}:kind==="unreachable"?{kind:"unavailable",reason:"infrastructure",detail:"",submitted:false}:kind==="open"?{kind:"partial",...fields,open:[{file,reason:"x",detail:""}]}:{kind:"verdict",...fields};
};
const run=async(answers:Readonly<Record<string,Answer>>|null,here:(file:string)=>boolean=()=>true,files:readonly string[]=FILES,counts?:Readonly<{passed:number;failed:number;skipped:number}>)=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-fleet-"));
 try{
  const live=join(directory,"live"),stage=join(directory,"stage"),seen={built:0,ran:[] as string[],asked:[] as string[],lines:[] as string[]};
  for(const file of FILES)put(live,file,"old");put(live,"MODULE.bazel","");mkdirSync(join(live,".cache"),{recursive:true});put(stage,"tree/"+FILES[0],"new");
  writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{[FILES[0]]:landHashV1(new TextEncoder().encode("old"))},deletes:[]}));
  const remote:LandRemotePortV1=async request=>{
   const [file]=request.gate.paths as [string],kind=answers![file]!;seen.asked.push(file);
   if(kind==="fault")throw Error("lost");
   if(kind==="silent")return await new Promise(done=>request.signal!.addEventListener("abort",()=>done({kind:"unavailable",reason:"cancelled",detail:""}),{once:true}));
   return answerOf(file,kind);
  };
  const result=await stageTestV1({root:live,directory:stage,files,language:"en",environment:{},notice:line=>{seen.lines.push(line);}},{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),remote:answers===null?null:remote,fleet:{headStartMilliseconds:200,silenceMilliseconds:300,parallel:4},
   build:async(_root,overlay)=>{seen.built++;for(const file of FILES)put(overlay,file,"x");},
   tests:async request=>{const [file]=request.files as [string];seen.ran.push(file);return here(file)?{passed:true,lines:[],...counts===undefined?{}:{counts}}:{passed:false,lines:["red here"],failures:[{file,names:[],detail:"red"}]};}});
  return {...seen,result,text:stagedTextDigestV1(landChangesetV1(stage).entries),left:existsSync(join(directory,"base"))};
 }finally{rmSync(directory,{recursive:true,force:true});}
};

test("the policy satisfies its schema, as ajv judges it",()=>{const validate=new Ajv({strict:true}).compile(schema);expect(validate(policy),JSON.stringify(validate.errors)).toBe(true);});

test("when workers answer every file nothing is prepared and nothing runs here; the lines name the machine and the staged text",async()=>{
 const green=await run({[FILES[0]]:"passed",[FILES[1]]:"passed",[FILES[2]]:"passed"});
 expect([green.result.status,green.built,green.ran,green.left,green.result.overlay]).toEqual(["passed",0,[],false,""]);
 for(const file of FILES)expect(green.result.lines.some(line=>line.includes(file)&&line.includes("g1-m99")&&line.includes(green.text.slice(0,12))),file).toBe(true);
 const red=await run({[FILES[0]]:"passed",[FILES[1]]:"failed",[FILES[2]]:"passed"});
 expect([red.result.status,red.built,red.ran]).toEqual(["failed",0,[]]);
 expect(red.result.lines.join("\n")).toContain("line of "+FILES[1]);
});

test("a file without a full run on a worker runs here, alone, and its verdict here counts",async()=>{
 for(const kind of ["open","not-verified","expired","no-machine","fault","silent"] as const){
  const green=await run({[FILES[0]]:"passed",[FILES[1]]:kind,[FILES[2]]:"passed"});
  expect([green.result.status,green.built,green.ran],kind).toEqual(["passed",1,[FILES[1]]]);
  expect((await run({[FILES[0]]:"passed",[FILES[1]]:kind,[FILES[2]]:"passed"},file=>file!==FILES[1])).result.status,kind).toBe("failed");
 }
 const both=await run({[FILES[0]]:"failed",[FILES[1]]:"open",[FILES[2]]:"passed"});
 expect([both.result.status,both.ran]).toEqual(["failed",[FILES[1]]]);
},60000);

test("a fleet nobody reaches costs the head start only, and a run without a fleet asks nobody",async()=>{
 const begin=Date.now(),none=await run({[FILES[0]]:"unreachable",[FILES[1]]:"unreachable",[FILES[2]]:"unreachable"});
 expect([none.result.status,none.ran]).toEqual(["passed",[...FILES]]);expect(Date.now()-begin).toBeLessThan(20000);
 const alone=await run(null);
 expect([alone.result.status,alone.ran,alone.asked]).toEqual(["passed",[...FILES],[]]);
},60000);

test("a green answer that names a gap for the file is no verdict, and a red one that does not name it neither",()=>{
 const fields={worker:"w",seconds:1,passed:true,lines:[]};
 expect(stageFleetVerdictV1("a",fields)?.passed).toBe(true);
 expect(stageFleetVerdictV1("a",{...fields,notVerified:[{file:"a",missing:"x"}]})).toBeUndefined();
 expect(stageFleetVerdictV1("a",{...fields,passed:false})).toBeUndefined();
 expect(stageFleetVerdictV1("a",{...fields,passed:false,failures:[{file:"a",names:[],detail:""}]})?.passed).toBe(false);
});

test("the line of a verdict names passed, failed and skipped cases, and a file with skipped cases only shows nothing, on a worker as here",async()=>{
 const green=await run({[FILES[0]]:"passed",[FILES[1]]:"passed",[FILES[2]]:"passed"});
 for(const line of green.result.lines.filter(text=>text.includes("g1-m99")))expect(line).toContain("3 passed, 0 failed, 1 skipped");
 const there=await run({[FILES[0]]:"passed",[FILES[1]]:"skipped",[FILES[2]]:"passed"});
 expect([there.result.status,there.ran]).toEqual(["nothing",[]]);expect(there.result.lines.find(line=>line.includes(FILES[1]))).toContain("NOTHING SHOWN on g1-m99");
 expect((await run({[FILES[0]]:"failed",[FILES[1]]:"skipped",[FILES[2]]:"passed"})).result.status).toBe("failed");
 const here=await run(null,()=>true,[FILES[0]],{passed:0,failed:0,skipped:4});
 expect(here.result.status).toBe("nothing");expect(here.result.lines.join("\n")).toContain("all 4 cases skipped");
 const some=await run(null,()=>true,[FILES[0]],{passed:1,failed:0,skipped:4});
 expect(some.result.status).toBe("passed");expect(some.result.lines.join("\n")).toContain("1 passed, 0 failed, 4 skipped");
},60000);

test("the result with every status satisfies its schema, as ajv judges it, and an unknown status does not",async()=>{
 const validate=new Ajv({strict:true}).compile(resultSchema),shown=(await run({[FILES[0]]:"passed",[FILES[1]]:"skipped",[FILES[2]]:"passed"})).result;
 expect(shown.status).toBe("nothing");expect(validate(shown),JSON.stringify(validate.errors)).toBe(true);
 for(const status of ["passed","failed","unverified","cancelled","banned"])expect(validate({...shown,status})).toBe(true);
 expect(validate({...shown,status:"empty"})).toBe(false);
});

test("the counted sentences exist in both languages with the same places and none hides a shared sentence",()=>{
 const places=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]!).sort();
 for(const [key,leaf] of Object.entries(counted.messages)){expect(places(leaf.de),key).toEqual(places(leaf.en));expect(leaf.de).not.toBe(leaf.en);expect(Object.keys(shared.messages)).not.toContain(key);}
});

test("counts add up, unknown ones stay unknown, and only known counts can show nothing",()=>{
 expect(landSumCountsV1([undefined,{passed:1,failed:0,skipped:2},{passed:2,failed:1,skipped:0}])).toEqual({passed:3,failed:1,skipped:2});
 expect([landSumCountsV1([]),landSumCountsV1([undefined])]).toEqual([undefined,undefined]);
 expect([undefined,{passed:0,failed:0,skipped:0},{passed:0,failed:0,skipped:3},{passed:1,failed:0,skipped:3},{passed:0,failed:1,skipped:0}].map(landNothingShownV1)).toEqual([false,true,true,false,false]);
});

test("a run that showed nothing ends with exit 4 and says so in both languages",async()=>{
 for(const [language,word] of [["en","is no pass"],["de","nicht bestanden"]] as const){
  const directory=mkdtempSync(join(tmpdir(),"stage-nothing-"));
  try{
   put(directory,"live/"+FILES[0],"old");put(directory,"live/MODULE.bazel","");mkdirSync(join(directory,"live/.cache"),{recursive:true});put(directory,"stage/tree/"+FILES[0],"new");
   writeFileSync(join(directory,"stage/stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{[FILES[0]]:landHashV1(new TextEncoder().encode("old"))},deletes:[]}));
   const lines:string[]=[],code=await runStageCliV1(join(directory,"live"),["test",join(directory,"stage"),"--",FILES[0]],{SEMIO_LANGUAGE:language},line=>{lines.push(line);},{directory:join(directory,"live"),notice:()=>{},run:{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),remote:async request=>answerOf(request.gate.paths[0]!,"skipped")}});
   expect(code).toBe(4);expect(lines.join("\n")).toContain(word);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
},60000);

test("a run that may not ask workers offers nothing and does not say so",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-never-")),lines:string[]=[];
 try{
  put(directory,"live/"+FILES[0],"old");put(directory,"live/MODULE.bazel","");mkdirSync(join(directory,"live/.cache"),{recursive:true});put(directory,"stage/tree/"+FILES[0],"new");
  writeFileSync(join(directory,"stage/stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{[FILES[0]]:landHashV1(new TextEncoder().encode("old"))},deletes:[]}));
  const stop=new AbortController();
  await stageTestV1({root:join(directory,"live"),directory:join(directory,"stage"),files:[FILES[0]],language:"en",environment:{[readLandPolicyV1().gates.remote.variable]:"never"},notice:line=>{lines.push(line);},signal:stop.signal},{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),build:async()=>{stop.abort();throw Error("stopped");}}).catch(()=>undefined);
  expect(lines.join("\n")).not.toContain("Offering");
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);
