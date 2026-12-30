/** 🔬️ Contract: a type error is refused only when it is new relative to the live tree (keyed by file, code and the whitespace-normalized content of the line, so a moved line and a changed message still match, and an error on a line the stage edited never does), whichever files the stage touches; an error the live tree has too lands as a bilingual warning recorded in the ledger of the live reds; the live diagnostics of a file are computed once per live revision of its inputs; and a result that cannot be read completely excuses nothing.
 * @see ../../🧬️schema/🔣️.json */
import {landEmptySuiteTablesV1} from "../../../🧪️tests/🗂️suite-tables/🟦️.ts";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {spawnSync} from "node:child_process";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {renderTypecheckResultV1} from "../../../../🔬️typecheck/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,type LandPolicyV1} from "../../../🟦️.ts";
import {landFleetPortsV1} from "../../../⌨️command/🟦️.ts";
import {landRunV1,type LandFlowPortsV1} from "../../../🧭️flow/🟦️.ts";
import {runLandBaselineV1} from "../../⌨️command/🟦️.ts";
import {LAND_BASELINE_POLICY_V1,landBaselineLedgerPathV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import {landTypecheckAnchorV1,landTypecheckBaselineV1,landTypecheckClassifyV1,landTypecheckDriftKnownV1,landTypecheckKeyV1,landTypecheckLedgerV1,landTypecheckLiveKeyV1,landTypecheckMeasureV1,landTypecheckNormalizeV1,landTypecheckParseV1,landTypecheckSplitV1,type LandTypecheckBaselinePortV1,type LandTypecheckKnownV1,type LandTypecheckRunV1,type LandTypecheckVerdictV1} from "../../🔬️typecheck/🟦️.ts";
import fixture from "./🔣️.json";

const here=import.meta.dir,python=testPythonV1(),checkout=(()=>{let directory=here;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const ajv=new Ajv({strict:false,allowUnionTypes:true}),compile=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`}),inRepo=(name:string,value:unknown)=>validateJsonSchemaSubset({$ref:`#/definitions/${name}`},value,schema as never);
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-tcbase-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{await run(directory);}finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
};
const A0="export const a:number=1;\nexport function f(){\n return 1;\n}\n",B0="import {a} from \"./a.ts\";\nexport const b=a;\n";
const mini=(directory:string)=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");write(root,"landings.md","# landings\n");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules",...landEmptySuiteTablesV1(root)]}} as unknown as LandPolicyV1;
 write(root,"lib/a.ts",A0);write(root,"lib/b.ts",B0);
 return {root,limits,cache,stage};
};
const stub:LandFlowPortsV1={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const request=(stage:string,language:"en"|"de"="en")=>({mode:"check" as const,directory:stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language,environment:{} as NodeJS.ProcessEnv});
const NOW=1_800_000_000_000,inSlot=()=>new Date(2026,10,27,12,3,0).getTime();
type Row={file:string;code:string;message:string;line?:number};
const render=(rows:readonly Row[],language:"en"|"de"="en",extra:Record<string,unknown>={}):string[]=>renderTypecheckResultV1({version:1,status:rows.length?"failed":"passed",seconds:1,files:2,importers:1,truncated:false,errors:rows.length,elsewhere:0,drift:[],diagnostics:rows.map(row=>({line:3,column:1,checked:true,...row})),...extra} as never,language).split("\n");
const RED:Row={file:"lib/b.ts",code:"TS2741",message:"Property 'finalLinks' is missing. lib/c.ts:9:5 'finalLinks' is declared here."};
const MOVED:Row={...RED,line:44,message:"Property 'finalLinks' is missing. lib/c.ts:2:17 'finalLinks' is declared here."};
const live=(rows:readonly Row[]|"throw",calls:string[]):LandTypecheckRunV1=>async request=>{
 calls.push(request.files.join(","));
 if(rows==="throw")throw Error("tsc lost");
 const mine=rows.filter(row=>request.files.includes(row.file));
 return {passed:mine.length===0,lines:render(mine,request.language)};
};
const BODY={"lib/a.ts":A0.replace("return 1","return 2")};
const land=async(env:ReturnType<typeof mini>,overlay:readonly string[],rows:readonly Row[]|"throw",edits:Record<string,string>,language:"en"|"de"="en",extra:Partial<LandFlowPortsV1>={},calls:string[]=[])=>{
 for(const [file,content] of Object.entries(edits)){landCheckoutV1(env.root,env.stage,[file],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),file,content);}
 const typecheckBaseline=landTypecheckBaselineV1({root:env.root,run:live(rows,calls),now:()=>NOW}),notes:string[]=[];
 const result=await landRunV1(env.root,request(env.stage,language),{...stub,typecheck:async()=>({passed:false,lines:overlay}),typecheckBaseline,cacheDirectory:env.cache,now:inSlot,notice:line=>notes.push(line),...extra},env.limits);
 const gate=result.gates.find(row=>row.id==="typecheck")!;
 return {result,calls,gate,text:gate.detail.join("\n"),notes,env};
};
const ledger=(root:string)=>JSON.parse(readFileSync(landBaselineLedgerPathV1(root),"utf8")) as {reds:unknown[];typecheck:{file:string;diagnostics:LandTypecheckKnownV1[];since:number}[]};

test("verdicts, ledger and cases satisfy the closed schema under both validators and mutations are rejected by both",()=>{
 const diagnostic={code:"TS2322",message:"Type 'a' is not assignable."},row={file:"lib/b.ts",key:"a".repeat(64),diagnostics:[diagnostic],at:5},red={file:"lib/b.ts",key:"a".repeat(64),diagnostics:[diagnostic],since:1,checkedAt:5};
 const documents:[string,unknown][]=[["Policy",LAND_BASELINE_POLICY_V1],["Diagnostic",diagnostic],["Diagnostic",{...diagnostic,anchor:"export const a:string=1;"}],["TypecheckRow",row],["TypecheckVerdicts",{version:1,rows:[row]}],["TypecheckRed",red],["Ledger",{version:1,at:9,reds:[],typecheck:[red]}],...fixture.cases.map(value=>["TypecheckCase",value] as [string,unknown]),...fixture.splits.map(value=>["SplitCase",value] as [string,unknown]),["Diagnostic",{code:"drift.arity",message:"n s 1 2"}],...fixture.normalize.map(value=>["NormalizeCase",value] as [string,unknown]),...fixture.programs.map(value=>["ProgramCase",value] as [string,unknown]),...fixture.anchor.map(value=>["AnchorCase",value] as [string,unknown]),...fixture.measure.map(value=>["MeasureCase",value] as [string,unknown])];
 for(const [name,value] of documents){expect(inRepo(name,value),name).toEqual([]);expect(compile(name)(value),name).toBe(true);}
 const mutations:[string,unknown][]=[["Diagnostic",{...diagnostic,code:"E1"}],["Diagnostic",{...diagnostic,code:"drift.unknown"}],["SplitCase",{...fixture.splits[0],unreadable:"no"}],["Diagnostic",{...diagnostic,message:""}],["Diagnostic",{...diagnostic,line:1}],["Diagnostic",{...diagnostic,anchor:""}],["Diagnostic",{...diagnostic,anchor:"x".repeat(401)}],["ProgramCase",{...fixture.programs[0],verdicts:["maybe"]}],["AnchorCase",{...fixture.anchor[0],line:"1"}],["TypecheckRow",{...row,key:"xyz"}],["TypecheckRow",{...row,extra:1}],["TypecheckVerdicts",{version:2,rows:[]}],["TypecheckRed",{...red,since:"1"}],["Ledger",{version:1,at:9,reds:[],typecheck:[{...red,extra:1}]}],["TypecheckCase",{...fixture.cases[0],verdicts:["maybe"]}],["TypecheckCase",{...fixture.cases[0],live:{"lib/b.ts":"x"}}],["NormalizeCase",{...fixture.normalize[0],roots:[""]}]];
 for(const [name,value] of mutations){expect(compile(name)(value),JSON.stringify(value)).toBe(false);expect(inRepo(name,value).length,JSON.stringify(value)).toBeGreaterThan(0);}
 const texts=schema.definitions.Texts.const as Record<string,{en:string;de:string}>,names=(value:string)=>[...value.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]!).sort();
 for(const key of Object.keys(texts).filter(key=>key.startsWith("typecheck.")||key.startsWith("list.typecheck."))){expect(texts[key]!.en.length,key).toBeGreaterThan(0);expect(names(texts[key]!.de),key).toEqual(names(texts[key]!.en));}
});

test("the verdict on each error row, the message normalization: the rule, the language-agnostic table and the independent Python implementation agree",()=>{
 const expected=fixture.cases.map(row=>row.verdicts as LandTypecheckVerdictV1[]),roots=(row:{roots:string[]})=>row.roots;
 expect(fixture.cases.map(row=>landTypecheckClassifyV1({rows:row.rows,live:row.live as Record<string,LandTypecheckKnownV1[]|null>}))).toEqual(expected);
 expect(fixture.normalize.map(row=>landTypecheckNormalizeV1(row.message,roots(row)))).toEqual(fixture.normalize.map(row=>row.expected));
 expect(python,"python3 is required for the independent model").toBeTruthy();
 const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify({...fixture,programs:[]}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {cases:unknown[];measure:string[][];normalize:string[];anchor:unknown[];programs:unknown[]};
 expect(fixture.anchor.map(row=>landTypecheckAnchorV1(row.source??undefined,row.line)??null)).toEqual(fixture.anchor.map(row=>row.expected));expect(model.anchor).toEqual(fixture.anchor.map(row=>row.expected));
 expect(model.cases).toEqual(expected);
 const measured=fixture.measure.map(row=>row.measured);expect(fixture.measure.map(row=>landTypecheckMeasureV1({files:row.files,limit:row.limit}))).toEqual(measured);expect(model.measure).toEqual(measured);expect(model.normalize).toEqual(fixture.normalize.map(row=>row.expected));
 expect(landTypecheckKeyV1("f.ts","TS1",undefined,"a  b")).toBe(landTypecheckKeyV1("f.ts","TS1",undefined,"a b"));expect(landTypecheckKeyV1("f.ts","TS1",undefined,"a")).not.toBe(landTypecheckKeyV1("g.ts","TS1",undefined,"a"));
 expect(landTypecheckKeyV1("f.ts","TS1","x;","one")).toBe(landTypecheckKeyV1("f.ts","TS1","x;","another"));expect(landTypecheckKeyV1("f.ts","TS1","x;","one")).not.toBe(landTypecheckKeyV1("f.ts","TS1","y;","one"));expect(landTypecheckKeyV1("f.ts","TS1","x;","one")).not.toBe(landTypecheckKeyV1("f.ts","TS1",undefined,"x;"));
});

const compileProgram=(files:Record<string,string>)=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-tcprog-"));
 try{
  for(const [file,text] of Object.entries(files))write(directory,file,text);
  const program=ts.createProgram(Object.keys(files).map(file=>join(directory,file)),{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,strict:true,noEmit:true,skipLibCheck:true,types:[],allowImportingTsExtensions:true});
  return ts.getPreEmitDiagnostics(program).filter(row=>row.file!==undefined).map(row=>({file:row.file!.fileName.slice(directory.length+1),line:row.file!.getLineAndCharacterOfPosition(row.start!).line+1,code:`TS${row.code}`,message:ts.flattenDiagnosticMessageText(row.messageText," ")}));
 }finally{rmSync(directory,{recursive:true,force:true});}
};

test("the TypeScript compiler on whole programs: a changed message, a reordered union and a line shift keep the identity, an error on a line the stage edited or beyond the live count is new, and the independent Python model agrees",()=>{
 const rows=fixture.programs.map(found=>{const row:{name:string;live:Record<string,string>;stage:Record<string,string>;verdicts:string[];messageChanged:boolean}=found;return {row,live:compileProgram(row.live),stage:compileProgram(row.stage)};});
 const verdicts=rows.map(({row,live,stage})=>{
  expect(live.length+stage.length,row.name).toBeGreaterThan(0);
  expect(stage.some(found=>!live.some(known=>known.message===found.message)),row.name).toBe(row.messageChanged);
  const known:Record<string,LandTypecheckKnownV1[]>={};
  for(const file of Object.keys(row.live))known[file]=live.filter(found=>found.file===file).map(found=>{const anchor=landTypecheckAnchorV1(row.live[found.file],found.line);return {code:found.code,message:found.message,...anchor===undefined?{}:{anchor}};});
  return landTypecheckClassifyV1({rows:stage.map(found=>({...found,anchor:landTypecheckAnchorV1(row.stage[found.file],found.line)})),live:known});
 });
 expect(verdicts).toEqual(fixture.programs.map(row=>row.verdicts as LandTypecheckVerdictV1[]));
 const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify({...fixture,programs:rows.map(({row,live,stage})=>({...row,liveDiagnostics:live,stageDiagnostics:stage}))}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);expect((JSON.parse(run.stdout) as {programs:unknown[]}).programs).toEqual(fixture.programs.map(row=>row.verdicts));
 const naive=rows.map(({live,stage})=>stage.map(found=>live.some(known=>known.file===found.file&&known.code===found.code&&known.message===found.message)?"live-red":"new"));
 expect(naive.flat().filter((verdict,index)=>verdict!==fixture.programs.flatMap(row=>row.verdicts)[index]).length,"the message identity of the old gate is refused by these programs").toBeGreaterThan(0);
});

test("the rendered result of `repo typecheck` is read back in both languages, and a result without its totals or with a different row count is not complete",()=>{
 const rows:Row[]=[RED,{file:"lib/x y.ts",code:"TS2322",message:"Type 'a: (b)' is not assignable to \"c\"."}];
 for(const language of ["en","de"] as const){
  const parsed=landTypecheckParseV1(render(rows,language));
  expect(parsed?.rows.map(row=>[row.file,row.code,row.message,row.line,row.column])).toEqual(rows.map(row=>[row.file,row.code,row.message,3,1]));expect(parsed?.errors).toBe(2);expect(parsed?.drift).toBe(0);
  expect(landTypecheckParseV1(render([],language))).toEqual({rows:[],drifts:[],errors:0,drift:0});
  expect(landTypecheckParseV1(render(rows,language).slice(0,-1))).toBeUndefined();
  expect(landTypecheckParseV1(render(rows,language,{errors:3}))?.errors).toBe(3);
  expect(landTypecheckParseV1([...render(rows,language,{drift:[{kind:"undeclared",declaration:"d.d.mts",script:"s.mjs",name:"n"}]})])?.drift).toBe(1);
 }
 expect(landTypecheckParseV1(["Error: boom"])).toBeUndefined();
});

test("an error the live tree has too, in a file the stage does not touch, lands with a bilingual warning and is recorded in the ledger, although its lines moved",scratch(async directory=>{
 const env=mini(directory),calls:string[]=[],first=await land(env,render([MOVED]),[RED],BODY,"en",{},calls);
 expect(first.result.status,JSON.stringify(first.result.gates)).toBe("checked");expect(first.gate.status).toBe("passed");expect(calls).toEqual(["lib/b.ts"]);
 expect(first.text).toContain("lib/b.ts: 1 type error(s) on the live tree too (TS2741), not caused by this stage; the landing goes on, the live red is recorded in .cache/f/land-baseline/live-reds.json");
 expect(first.notes.some(line=>line.includes("on the live tree too"))).toBe(true);
 const saved=ledger(env.root);expect(saved.typecheck.map(row=>[row.file,row.diagnostics.map(found=>found.code)])).toEqual([["lib/b.ts",["TS2741"]]]);expect(saved.reds).toEqual([]);expect(inRepo("Ledger",saved)).toEqual([]);
 const german=mini(join(directory,"de")),again=await land(german,render([MOVED],"de"),[RED],BODY,"de");
 expect(again.gate.status).toBe("passed");expect(again.text).toContain("lib/b.ts: 1 Typfehler auch auf dem Live-Baum (TS2741), nicht von dieser Stage verursacht; die Landung geht weiter");
}));

test("a new error the stage causes in a file the stage does not touch is refused, naming why, whether the live file is green or red with other errors",scratch(async directory=>{
 const env=mini(directory),green=await land(env,render([RED]),[],BODY);
 expect(green.result.status).toBe("failed");expect(green.gate.status).toBe("failed");expect(green.text).toContain("lib/b.ts(3,1): error TS2741: Property 'finalLinks' is missing.");expect(green.text).toContain("[not on the live tree: caused by this stage]");expect(existsSync(landBaselineLedgerPathV1(env.root))).toBe(true);expect(ledger(env.root).typecheck).toEqual([]);
 const other=mini(join(directory,"o")),mixed=await land(other,render([RED,{...RED,code:"TS2322",message:"A new one."}]),[RED],BODY);
 expect(mixed.gate.status).toBe("failed");expect(mixed.text).toContain("on the live tree too (TS2741)");expect(mixed.notes.filter(line=>line.includes("[not on the live tree: caused by this stage]")).length,"the notice names the error the stage causes").toBe(1);expect(mixed.notes.some(line=>line.includes("error TS2322: A new one."))).toBe(true);expect(mixed.text).toContain("lib/b.ts(3,1): error TS2322: A new one. [not on the live tree: caused by this stage]");expect(mixed.text).not.toContain("error TS2741");
 const twice=mini(join(directory,"t")),copy=await land(twice,render([RED,MOVED]),[RED],BODY);
 expect(copy.gate.status).toBe("failed");expect(copy.text.match(/\[not on the live tree: caused by this stage\]/gu)?.length).toBe(1);
}));

test("an error in a file the stage touches is judged by identity: the same one on the live tree lands and is asked there, a new one is refused",scratch(async directory=>{
 const env=mini(directory),calls:string[]=[],same=await land(env,render([{...RED,file:"lib/a.ts",line:2}]),[{...RED,file:"lib/a.ts",line:2}],BODY,"en",{},calls);
 expect(same.gate.status,same.text).toBe("passed");expect(calls).toEqual(["lib/a.ts"]);expect(same.text).toContain("lib/a.ts: 1 type error(s) on the live tree too (TS2741)");
 const other=mini(join(directory,"n")),fresh=await land(other,render([{...RED,file:"lib/a.ts",line:2,code:"TS2322"}]),[{...RED,file:"lib/a.ts",line:2}],BODY);
 expect(fresh.gate.status).toBe("failed");expect(fresh.text).toContain("error TS2322");expect(fresh.text).toContain("[not on the live tree: caused by this stage]");
}));

const B1="import {a} from \"./a.ts\";\nexport const b:string=a;\n";
test("an error on the live tree whose message changed with the stage, or whose line moved, still lands; an error on a line the stage edited is refused",scratch(async directory=>{
 const base:Row={file:"lib/b.ts",code:"TS2322",message:"Type 'number' is not assignable to type 'string'.",line:2},changed:Row={...base,message:"Type '{ a: number; z: number; }' is not assignable to type 'string'."};
 const put=(name:string)=>{const env=mini(join(directory,name));write(env.root,"lib/b.ts",B1);return env;};
 const message=await land(put("m"),render([changed]),[base],BODY);
 expect(message.gate.status,message.text).toBe("passed");expect(message.text).toContain("lib/b.ts: 1 type error(s) on the live tree too (TS2322)");
 const moved=await land(put("s"),render([{...changed,line:5}]),[base],{...BODY,"lib/b.ts":"// one\n// two\n// three\n"+B1});
 expect(moved.gate.status,moved.text).toBe("passed");
 const edited=await land(put("e"),render([{...changed,line:2}]),[base],{...BODY,"lib/b.ts":B1.replace("b:string=a","b:string=a+1")});
 expect(edited.gate.status).toBe("failed");expect(edited.text).toContain("[not on the live tree: caused by this stage]");
 const added=await land(put("n"),render([changed,{...changed,line:3}]),[base],{...BODY,"lib/b.ts":B1+"export const c:string=a;\n"});
 expect(added.gate.status).toBe("failed");expect(added.text.match(/\[not on the live tree: caused by this stage\]/gu)?.length).toBe(1);
}));

test("an error in an importer of a changed declaration is judged by identity too: the live tree has it and it lands, a new one is refused",scratch(async directory=>{
 const env=mini(directory),calls:string[]=[],changed=await land(env,render([RED]),[RED],{"lib/a.ts":A0.replace("a:number=1","a:number=2")},"en",{},calls);
 expect(changed.gate.status,changed.text).toBe("passed");expect(calls).toEqual(["lib/b.ts"]);
 const other=mini(join(directory,"o")),fresh=await land(other,render([{...RED,code:"TS2322",message:"Type 'number' is not assignable to type 'string'."}]),[RED],{"lib/a.ts":A0.replace("a:number=1","a:number=2")});
 expect(fresh.gate.status).toBe("failed");expect(fresh.text).toContain("[not on the live tree: caused by this stage]");
}));

test("a result that cannot be read completely keeps the refusal and asks nothing: no totals, a different row count, a different drift row count",scratch(async directory=>{
 const calls:string[]=[],cases:[string,string[]][]=[["cut tail",render([RED]).slice(0,-1)],["row count",render([RED],"en",{errors:2})],["drift count",render([RED],"en",{drift:[{kind:"undeclared",declaration:"d.d.mts",script:"s.mjs",name:"n"}]}).filter(line=>!line.includes("is not declared"))],["not a result",["boom"]]];
 for(const [name,lines] of cases){
  const env=mini(join(directory,name.replace(/\W/gu,"_"))),found=await land(env,lines,[RED],BODY,"en",{},calls);
  expect(found.gate.status,name).toBe("failed");expect(found.text,name).not.toContain("on the live tree too");
 }
 expect(calls).toEqual([]);
}));

test("a live type check that fails or names no complete result is measured once more and then leaves the gate unverified, never the error caused by the stage, and is not cached",scratch(async directory=>{
 const env=mini(directory),calls:string[]=[],lost=await land(env,render([RED]),"throw",BODY,"en",{},calls);
 expect(lost.gate.status).toBe("unverified");expect(lost.gate.reason).toBe("baseline");expect(calls).toEqual(["lib/b.ts","lib/b.ts"]);expect(lost.text).toContain("the baseline of the live tree did not complete (the run failed: tsc lost): this is not a verdict on the change");expect(lost.text).not.toContain("caused by this stage");
 expect(existsSync(join(dirname(landBaselineLedgerPathV1(env.root)),LAND_BASELINE_POLICY_V1.typecheckVerdictsFile))).toBe(false);
 const silent=mini(join(directory,"s")),cut=landTypecheckBaselineV1({root:silent.root,run:async()=>({passed:false,lines:["boom"]}),now:()=>NOW}),answer=await cut({files:["lib/b.ts"],language:"en"});
 expect(answer.map(row=>[row.file,row.status,row.cached])).toEqual([["lib/b.ts","unverified",false]]);expect(existsSync(landBaselineLedgerPathV1(silent.root))).toBe(false);
 expect((await cut({files:["lib/missing.ts"],language:"en"}))[0]).toMatchObject({status:"unknown"});
}));

test("the live diagnostics of a file are computed once per live revision of its inputs, and again when its import closure changes",scratch(async directory=>{
 const env=mini(directory),calls:string[]=[],first=await land(env,render([RED]),[RED],BODY,"en",{},calls);
 expect(first.gate.status).toBe("passed");expect(calls).toEqual(["lib/b.ts"]);
 const second=await land(env,render([RED]),[RED],BODY,"en",{},calls);
 expect(second.gate.status).toBe("passed");expect(calls).toEqual(["lib/b.ts"]);
 write(env.root,"lib/b.ts",B0+"export const more=1;\n");
 expect((await land(env,render([RED]),[RED],BODY,"en",{},calls)).gate.status).toBe("passed");expect(calls).toEqual(["lib/b.ts","lib/b.ts"]);
 write(env.root,"lib/d.ts","export const d=1;\n");write(env.root,"lib/b.ts",B0+"import {d} from \"./d.ts\";\nexport const more=d;\n");
 expect((await land(env,render([RED]),[RED],BODY,"en",{},calls)).gate.status).toBe("passed");expect(calls.length).toBe(3);
 write(env.root,"lib/d.ts","export const d=2;\n");
 expect((await land(env,render([RED]),[RED],BODY,"en",{},calls)).gate.status).toBe("passed");expect(calls.length).toBe(4);
 expect((await land(env,render([RED]),[RED],BODY,"en",{},calls)).gate.status).toBe("passed");expect(calls.length).toBe(4);
 expect(ledger(env.root).typecheck[0]!.since).toBe(NOW);
}));

test("a worker verdict is read from its whole returned tail, not from the last lines the gate shows",scratch(async directory=>{
 const env=mini(directory),many:Row[]=Array.from({length:15},(_,index)=>({...RED,message:`Problem number ${index}.`})),tail=render(many).join("\n");
 const remote:NonNullable<LandFlowPortsV1["remote"]>=async request=>request.gate.kind==="typecheck"?{kind:"verdict",worker:"g1-m15",seconds:3,passed:false,lines:tail.split("\n").slice(-12),tail}:{kind:"unavailable",reason:"disabled",detail:""};
 const found=await land(env,[],many,BODY,"en",{remote,typecheck:async()=>{throw Error("not here");}});
 expect(found.gate.status,found.text).toBe("passed");expect(found.gate.ran?.kind).toBe("fleet");expect(found.text).toContain("lib/b.ts: 15 type error(s) on the live tree too");
 const cutTail=mini(join(directory,"c")),shown=await land(cutTail,[],many,BODY,"en",{remote:async request=>request.gate.kind==="typecheck"?{kind:"verdict",worker:"g1-m15",seconds:3,passed:false,lines:tail.split("\n").slice(-12),tail:tail.slice(400)}:{kind:"unavailable",reason:"disabled",detail:""},typecheck:async()=>{throw Error("not here");}});
 expect(shown.gate.status).toBe("failed");
}));

test("the fleet ports of a landing carry the typecheck baseline, `land verify` none",()=>{
 expect(typeof landFleetPortsV1(checkout,{} as NodeJS.ProcessEnv,policy as unknown as LandPolicyV1,true).typecheckBaseline).toBe("function");
 expect(landFleetPortsV1(checkout,{} as NodeJS.ProcessEnv,policy as unknown as LandPolicyV1,false).typecheckBaseline).toBeUndefined();
});

test("the list names the files with type errors on the live tree in both languages and as the ledger document, and drops a file whose inputs changed",scratch(async directory=>{
 const env=mini(directory),run=landTypecheckBaselineV1({root:env.root,run:live([RED],[]),now:()=>NOW});
 await run({files:["lib/b.ts"],language:"en"});
 const out:string[]=[],list=async(language:"en"|"de",json:boolean)=>{await runLandBaselineV1(env.root,{list:true,json,dryRun:false,language,port:async()=>[],write:text=>out.push(text),notice:()=>{},cancelled:()=>Error("cancelled")});};
 await list("en",false);await list("de",false);await list("en",true);
 expect(out[0]).toBe("1 file(s) with type errors on the live tree (ledger .cache/f/land-baseline/live-reds.json):\n  lib/b.ts: 1 type error(s): TS2741 (red since 2027-01-15 08:00)");
 expect(out[1]).toContain("1 Datei(en) mit Typfehlern auf dem Live-Baum");expect(out[1]).toContain("lib/b.ts: 1 Typfehler: TS2741 (rot seit 2027-01-15 08:00)");
 expect(inRepo("Ledger",JSON.parse(out[2]!))).toEqual([]);expect(JSON.parse(out[2]!).typecheck.map((row:{file:string})=>row.file)).toEqual(["lib/b.ts"]);
 write(env.root,"lib/a.ts",A0+"export const moved=1;\n");
 await list("en",false);expect(out[3]).toBe("no test file is red on the live tree according to the ledger .cache/f/land-baseline/live-reds.json");
 expect(landTypecheckLedgerV1(env.root,NOW).typecheck).toEqual([]);
}));

test("a file whose import closure is too large to digest is still measured on the live tree, bounded, never cached, and a file the live tree lacks is never measured",scratch(async directory=>{
 const env=mini(directory),size=520;
 for(let index=0;index<size;index++)write(env.root,`lib/chain/c${index}.ts`,index+1<size?`import {v} from "./c${index+1}.ts";\nexport const w${index}=v;\n`:"export const v=1;\n");
 write(env.root,"lib/chain/entry.ts",'import {w0} from "./c0.ts";\nexport const e:string=w0;\n');
 const calls:string[]=[],entry:Row={file:"lib/chain/entry.ts",code:"TS2322",message:"Type 'number' is not assignable to type 'string'."},run=landTypecheckBaselineV1({root:env.root,run:live([entry],calls),now:()=>NOW});
 const first=await run({files:["lib/chain/entry.ts","lib/chain/new.ts"],language:"en"});
 expect(calls).toEqual(["lib/chain/entry.ts"]);
 expect(first.map(row=>[row.file,row.status,row.cached])).toEqual([["lib/chain/entry.ts","failed",false],["lib/chain/new.ts","unknown",false]]);
 expect(first[0]!.diagnostics).toEqual([{code:"TS2322",message:entry.message}]);expect(first[1]!.reason).toContain("too large or missing");
 await run({files:["lib/chain/entry.ts"],language:"en"});expect(calls).toEqual(["lib/chain/entry.ts","lib/chain/entry.ts"]);
 expect(landTypecheckLedgerV1(env.root,NOW).typecheck).toEqual([]);
}));

const SPLIT_PORT=(lines:readonly string[]):LandTypecheckBaselinePortV1=>async request=>{
 const parsed=landTypecheckParseV1(lines)!;
 return request.files.map(file=>{const diagnostics=[...parsed.rows.filter(row=>row.file===file).map(row=>({code:row.code,message:row.message})),...parsed.drifts.filter(row=>row.declaration===file).map(landTypecheckDriftKnownV1)];return {file,status:diagnostics.length?"failed" as const:"passed" as const,diagnostics,cached:false};});
};

test("the classification of rendered typecheck results, errors and declaration drift, gives the same verdicts as the recorded FR1d gate, the language-agnostic table and the independent Python reading",async()=>{
 const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify({...fixture,programs:[]}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {splits:{unreadable:boolean;verdicts:string[];passed:boolean}[];normalize:string[]};
 for(const [index,row] of fixture.splits.entries()){
  const found=await landTypecheckSplitV1({lines:row.lines,root:row.root,overlay:row.overlay,port:SPLIT_PORT(row.live),language:"en"});
  expect(found===undefined,row.name).toBe(row.unreadable);
  expect(model.splits[index],row.name).toEqual({unreadable:row.unreadable,verdicts:row.verdicts,passed:row.passed});
  if(found===undefined)continue;
  expect(found.passed,row.name).toBe(row.passed);
  const refused=row.verdicts.filter(verdict=>verdict!=="live-red").length;
  expect(found.lines.filter(line=>line.includes("[not on the live tree: caused by this stage]")).length,row.name).toBe(refused);
  expect(found.warnings.length>0,row.name).toBe(row.verdicts.includes("live-red"));
 }
 const recorded=await landTypecheckSplitV1({lines:fixture.splits[0]!.lines,root:fixture.splits[0]!.root,overlay:fixture.splits[0]!.overlay,port:SPLIT_PORT(fixture.splits[0]!.live),language:"en"});
 expect(recorded?.passed).toBe(true);expect(recorded?.refused).toEqual([]);expect(recorded?.preexisting.some(file=>file.endsWith("/🟨️.d.mts"))).toBe(true);
 expect(recorded?.warnings.join("\n")).toContain("drift.undeclared");
 const german=await landTypecheckSplitV1({lines:fixture.splits[4]!.lines,root:fixture.splits[4]!.root,overlay:fixture.splits[4]!.overlay,port:SPLIT_PORT(fixture.splits[4]!.live),language:"de"});
 expect(german?.passed).toBe(true);expect(german?.warnings[0]).toContain("auch auf dem Live-Baum");
 const fresh=await landTypecheckSplitV1({lines:fixture.splits[1]!.lines,root:fixture.splits[1]!.root,overlay:fixture.splits[1]!.overlay,port:SPLIT_PORT(fixture.splits[1]!.live),language:"en"});
 expect(fresh?.lines.find(line=>line.includes("brandNewExportV1"))).toBe("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏛️service/🌐️host/🟨️.d.mts: export brandNewExportV1 is not declared [not on the live tree: caused by this stage]");
 expect(fresh?.refused).toEqual(["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏛️service/🌐️host/🟨️.d.mts"]);
});

const DRIFT={kind:"undeclared" as const,declaration:"lib/d.d.mts",script:"lib/d.mjs",name:"sliceQuietSinceV1"};
const driftLive=(on:boolean,calls:string[]):LandTypecheckRunV1=>async request=>{
 calls.push(request.files.join(","));
 const rows=request.files.includes("lib/b.ts")?[RED]:[],drift=on&&request.files.includes("lib/d.d.mts")?[DRIFT]:[];
 return {passed:rows.length+drift.length===0,lines:render(rows,request.language,{drift,status:rows.length+drift.length?"failed":"passed"})};
};
const withDeclaration=(directory:string)=>{const env=mini(directory);write(env.root,"lib/d.mjs","export function sliceQuietSinceV1(a){return a;}\n");write(env.root,"lib/d.d.mts","export {};\n");return env;};

test("a declaration drift the live tree has too lands next to a live type error and is recorded in the ledger; a drift only the stage causes is refused; the live key follows the script of the declaration",scratch(async directory=>{
 const calls:string[]=[],stage=render([RED],"en",{drift:[DRIFT]}),env=withDeclaration(directory);
 const same=await (async()=>{
  for(const [file,content] of Object.entries(BODY)){landCheckoutV1(env.root,env.stage,[file],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),file,content);}
  const typecheckBaseline=landTypecheckBaselineV1({root:env.root,run:driftLive(true,calls),now:()=>NOW});
  const result=await landRunV1(env.root,request(env.stage),{...stub,typecheck:async()=>({passed:false,lines:stage}),typecheckBaseline,cacheDirectory:env.cache,now:inSlot,notice:()=>{}},env.limits);
  return result.gates.find(row=>row.id==="typecheck")!;
 })();
 expect(same.status,same.detail.join("\n")).toBe("passed");expect(same.detail.join("\n")).toContain("lib/d.d.mts: 1 type error(s) on the live tree too (drift.undeclared)");
 expect(calls).toEqual(["lib/b.ts,lib/d.d.mts"]);
 const saved=ledger(env.root);expect(saved.typecheck.map(row=>[row.file,row.diagnostics.map(found=>found.code)])).toEqual([["lib/b.ts",["TS2741"]],["lib/d.d.mts",["drift.undeclared"]]]);expect(inRepo("Ledger",saved)).toEqual([]);
 const caused=withDeclaration(join(directory,"c"));
 for(const [file,content] of Object.entries(BODY)){landCheckoutV1(caused.root,caused.stage,[file],{lane:"T1",title:"Test landing"},caused.root,caused.limits);write(join(caused.stage,"tree"),file,content);}
 const refusal=await landRunV1(caused.root,request(caused.stage),{...stub,typecheck:async()=>({passed:false,lines:stage}),typecheckBaseline:landTypecheckBaselineV1({root:caused.root,run:driftLive(false,[]),now:()=>NOW}),cacheDirectory:caused.cache,now:inSlot,notice:()=>{}},caused.limits);
 const gate=refusal.gates.find(row=>row.id==="typecheck")!;
 expect(gate.status).toBe("failed");expect(gate.detail.join("\n")).toContain("lib/d.d.mts: export sliceQuietSinceV1 is not declared [not on the live tree: caused by this stage]");expect(gate.detail.join("\n")).not.toContain("error TS2741");
 const before=landTypecheckLiveKeyV1(env.root,"lib/d.d.mts"),declared=landTypecheckLiveKeyV1(env.root,"lib/b.ts");
 expect(before).toBeDefined();write(env.root,"lib/d.mjs","export function sliceQuietSinceV1(a,b){return a+b;}\n");
 expect(landTypecheckLiveKeyV1(env.root,"lib/d.d.mts")).not.toBe(before);expect(landTypecheckLiveKeyV1(env.root,"lib/b.ts")).toBe(declared);
}));
