/** 🚫️ Law: a banned test file starts nowhere it is not allowed: the list is data under its schema, read from the live checkout at the start; a named banned file does not start and keeps the call from passing, a selected one is left out and counts as not run, so no gate is proven by it; one supervised file can be let through, never all. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import real from "../🔣️.json" with {type:"json"};
import carried from "../📌️built-in/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {readTestFileBansV1,testFileBannedV1,testFileFolderBannedV1,testFilePlaceV1,TEST_FILE_BANNED_EXIT_V1,TEST_FILE_PLACE_VARIABLE_V1,type TestFilePlaceV1} from "../🟦️.ts";
import {runTestFileCliV1} from "../../⌨️command/🟦️.ts";
import {landTestFilesV1,landTestRowsV1} from "../../../🚉️land/🔬️gates/🟦️.ts";

const root=(()=>{let folder=import.meta.dir;while(!Bun.file(folder+"/MODULE.bazel").size&&folder!==dirname(folder))folder=dirname(folder);return folder;})();
const LIST="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🚫️banned/🔣️.json";
const PROCESS="🧰️framework/🔨️modules/🏃️process";
const harmless="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/⏱️remote-race/🟦️.ts";
const put=(folder:string,path:string,text:string):void=>{mkdirSync(dirname(join(folder,path)),{recursive:true});writeFileSync(join(folder,path),text);};
const scratch=(body:(folder:string)=>void|Promise<void>)=>async()=>{const folder=mkdtempSync(join(tmpdir(),"banned-"));try{await body(folder);}finally{rmSync(folder,{recursive:true,force:true});}};
const ban=(folder:string,allowed:unknown="never"):string=>{put(folder,LIST,JSON.stringify({...real,rows:[{path:harmless,reason:{en:"probe",de:"Probe"},allowed}]}));return folder;};

test("the list and the table follow the schema, and every row of the list names a path of the checkout",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate(schema,real),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate({...schema,$id:undefined},{...real,rows:fixture.rows}),JSON.stringify(ajv.errors)).toBe(true);
});

test("the module and the independent Python reading refuse the same calls",scratch(folder=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({rows:fixture.rows,cases:fixture.cases,selectionRows:fixture.selectionRows,selections:fixture.selections,real:real.rows,root,pairs:[]}),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const read=JSON.parse(oracle.stdout) as {refused:boolean[];selections:string[][];missing:string[];unprotected:string[]};
 expect(read.selections).toEqual(fixture.selections.map(row=>row.refused));
 for(const row of fixture.selections){
  const files=row.kind==="folder"?testFileFolderBannedV1(row.selection,fixture.selectionRows):row.files;
  const found=testFileBannedV1({root:folder,liveRoot:folder,files,place:"testFile",environment:{},language:"en",selection:row.selection},{rows:fixture.selectionRows});
  expect([...found.refused.keys()],row.name).toEqual(row.refused);
  for(const file of row.refused)expect(found.refused.get(file),row.name).toContain(row.selection+" contains "+file);
 }
 expect([read.missing,read.unprotected]).toEqual([[],[]]);
 expect(read.refused).toEqual(fixture.cases.map(row=>row.refused));
 for(const row of fixture.cases){
  put(folder,row.file,row.text);
  const found=testFileBannedV1({root:folder,liveRoot:folder,files:[row.file],place:row.place as TestFilePlaceV1,environment:row.environment,language:"en"},{rows:fixture.rows});
  expect(found.refused.has(row.file),row.name).toBe(row.refused);
 }
}));

test("a refusal says the reason and the allowed way in both languages, and a supervised run is shown",()=>{
 for(const [language,word] of [["en","Allowed: as repo stage test"],["de","Erlaubt: als repo stage test"]] as const){
  const found=testFileBannedV1({root,liveRoot:root,files:["a/t.ts"],place:"testFile",environment:{},language},{rows:fixture.rows});
  expect(found.notices.join("\n")).toContain(word);
  expect(found.notices.join("\n")).toContain(fixture.rows[0]!.reason[language]);
 }
 expect(testFileBannedV1({root,liveRoot:root,files:["a/t.ts"],place:"testFile",environment:{SEMIO_TEST_FILE_SUPERVISED:"a/t.ts: watched"},language:"en"},{rows:fixture.rows}).notices.join()).toContain("watched");
 expect([testFilePlaceV1({},false),testFilePlaceV1({},true),testFilePlaceV1({[TEST_FILE_PLACE_VARIABLE_V1]:"worker"},true)]).toEqual(["testFile","stageRun","worker"]);
});

test("an old text of a protected file says that it lacks its protection, supervised or not",scratch(folder=>{
 put(folder,"e/t.ts","run(real)");
 for(const [language,words] of [["en","old text without its protection"],["de","alte Fassung ohne ihren Schutz"]] as const){
  const found=testFileBannedV1({root:folder,liveRoot:folder,files:["e/t.ts"],place:"testFile",environment:{SEMIO_TEST_FILE_SUPERVISED:"e/t.ts: watched"},language},{rows:fixture.rows});
  expect(found.refused.get("e/t.ts")).toContain(words);
  expect(found.refused.get("e/t.ts")).toContain("unreal(");
 }
}));

const PAIRS="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🚫️banned";

test("both lists are valid under the one schema, and nothing asks them to be equal",()=>{
 const ajv=new Ajv({strict:false}),check=ajv.compile(schema);
 for(const list of [real,carried])expect(check(list),JSON.stringify(check.errors)).toBe(true);
});

test("the live list and the built-in one hold together, the stricter row wins, a damaged one is named and only two damaged ones stop everything, as the independent Python reading says",scratch(folder=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({rows:[],cases:[],selectionRows:[],selections:[],real:[],root,pairs:fixture.pairs}),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect((JSON.parse(oracle.stdout) as {pairs:{refused:boolean;problems:number}[]}).pairs).toEqual(fixture.pairs.map(row=>({refused:row.refused,problems:row.problems})));
 const parsed=(text:string|null):unknown=>{try{return text===null?undefined:JSON.parse(text);}catch{return text;}};
 for(const row of fixture.pairs){
  rmSync(join(folder,LIST),{force:true});
  if(row.live!==null)put(folder,LIST,row.live);
  put(folder,row.file,row.text);
  for(const language of ["en","de"] as const){
   const bans=readTestFileBansV1(folder,parsed(row.builtIn)),found=testFileBannedV1({root:folder,liveRoot:folder,files:[row.file],place:row.place as TestFilePlaceV1,environment:{},language},bans);
   expect([found.refused.has(row.file),bans.problems?.length??0],row.name).toEqual([row.refused,row.problems]);
   const said=found.notices.join("\n");
   if(row.problems===1&&bans.problems![0]!.which==="live")expect(said,row.name).toContain(join(folder,LIST));
   if(row.problems===2)expect(said,row.name).toContain(language==="en"?"no test file starts":"keine Testdatei startet");
  }
 }
}));

test("a landing gate with one banned and one green file is not red and names the banned one",async()=>{
 const banned=PAIRS+"/x/banned.test.ts",green=PAIRS+"/x/green.test.ts",overlay=realpathSync(mkdtempSync(join(tmpdir(),"banned-gate-")));
 const answer=(file:string,row:object,status:string)=>JSON.stringify({version:1,status,seconds:0,bail:false,counts:{passed:0,failed:0,skipped:0,notRun:0},files:[{file,mode:"plain",table:null,suite:"plain",seconds:0,...row}]});
 try{
  const outcome=await landTestFilesV1({overlay,language:"en",files:[banned,green]} as never,{run:(async(_root:string,args:readonly string[],_environment:unknown,write:(line:string)=>void)=>{
   const file=args[args.length-1]!;
   write(file===banned?answer(file,{status:"not-run",notRun:"banned",error:"invented ban of "+file},"incomplete"):answer(file,{status:"passed",pass:1,fail:0},"passed"));
   return file===banned?TEST_FILE_BANNED_EXIT_V1:0;
  }) as never});
  expect([outcome.passed,outcome.failures?.length??0]).toEqual([true,0]);
  expect(outcome.notVerified?.map(row=>[row.file,row.banned,row.fault])).toEqual([[banned,true,undefined]]);
  expect(outcome.lines.join("\n")).toContain("invented ban of "+banned);
 }finally{rmSync(overlay,{recursive:true,force:true});}
});

const other="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🚫️banned/🧪️tests/🟦️.ts";
const call=async(folder:string,files:readonly string[],red=false,overlay=false)=>{
 const out:string[]=[],notices:string[]=[];let started=0;
 const capacity=(async()=>{started++;process.stdout.write(red?" 0 pass\n 1 fail\n":" 1 pass\n 0 fail\n");if(red)throw Error("a red file");}) as never;
 const code=await runTestFileCliV1(root,["--json","--",...files],{SEMIO_TEST_FILE_OFFLOAD:"never",SEMIO_LANGUAGE:"en"},line=>out.push(line),{notice:line=>notices.push(line),ban:{liveRoot:folder,overlay},run:{capacity,capacityWaitMs:null,ensureWarden:()=>{},notice:()=>{}}});
 const result=out.length?JSON.parse(out.join("\n")) as {status:string;files:{file:string;status:string;notRun?:string}[]}:undefined;
 return {code,started,result,notices:notices.join("\n")};
};

test("a named banned file does not start, stands in the result and gives the call its own exit code",scratch(async folder=>{
 const found=await call(ban(folder),[harmless]);
 expect([found.code,found.started,found.result?.status,found.result?.files.map(row=>row.notRun)]).toEqual([TEST_FILE_BANNED_EXIT_V1,0,"incomplete",["banned"]]);
 expect(found.notices).toContain("probe");
}));

test("beside a green file the banned one still keeps the call from passing; beside a red one the call fails",scratch(async folder=>{
 const green=await call(ban(folder),[harmless,other]);
 expect([green.code,green.started,green.result?.files.map(row=>row.status).sort()]).toEqual([TEST_FILE_BANNED_EXIT_V1,1,["not-run","passed"]]);
 const red=await call(ban(folder),[harmless,other],true);
 expect([red.code,red.started,red.result?.status]).toEqual([1,1,"failed"]);
}));

test("without a live list the built-in one holds, and one line says so",scratch(async folder=>{
 const found=await call(folder,[other]);
 expect([found.code,found.started]).toEqual([0,1]);
 expect(found.notices.split(join(folder,LIST)).length-1).toBe(1);
}));

test("a selected banned file in a gate run proves nothing and reddens nothing",scratch(async folder=>{
 const found=await call(ban(folder),[harmless],false,true),rows=landTestRowsV1(found.result);
 expect([found.code,found.started]).toEqual([TEST_FILE_BANNED_EXIT_V1,0]);
 expect(rows.notVerified.map(row=>[row.file,row.banned,row.fault])).toEqual([[harmless,true,undefined]]);
 expect(rows.failures).toEqual([]);
}));

test("a folder that contains a banned file starts nothing and names both",scratch(async folder=>{
 const selected=dirname(dirname(harmless)),found=await call(ban(folder),[selected]);
 expect([found.code,found.started,found.result]).toEqual([TEST_FILE_BANNED_EXIT_V1,0,undefined]);
 expect(found.notices).toContain(selected+" contains "+harmless);
}));

/** 🧫️ A child that runs one suite of invented files through the guarded runner; each file writes a marker the moment it is loaded, so a marker is the proof that it started. */
const suiteChild=(checkout:string,suite:object):string=>[
 "const{createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("+JSON.stringify(pathToFileURL(join(root,PROCESS,"🧭️routing/📥️invocation/🏃️process/🟦️.ts")).href)+");",
 "const{runProcessTestSuiteV1}=await import("+JSON.stringify(pathToFileURL(resolve(import.meta.dir,"../🗂️suite/🟦️.ts")).href)+");",
 "const table={version:1,suites:["+JSON.stringify(suite)+"],codeSuites:[],helpers:[]};",
 "await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:'suites',maximumElapsedMilliseconds:120000},{owner:'suites'},Date.now()),async invocation=>{await runProcessTestSuiteV1({invocation,root:"+JSON.stringify(checkout)+",checkout:"+JSON.stringify(checkout)+",table,suite:'mixed',owner:'suites',output:"+JSON.stringify(join(checkout,"out"))+",environment:{...process.env,SEMIO_LANGUAGE:'en'}});});"
].join("\n");

test("a suite that lists a banned file runs the others, never loads that one, and does not pass",scratch(folder=>{
 const checkout=realpathSync(folder),mark=(name:string)=>'import {test} from "bun:test";import {writeFileSync} from "node:fs";writeFileSync('+JSON.stringify(join(checkout,name+".ran"))+',"");test("t",()=>{});\n';
 put(checkout,"MODULE.bazel","\n");put(checkout,"area/🧪️tests/banned.test.ts",mark("banned"));put(checkout,"area/🧪️tests/free.test.ts",mark("free"));
 put(checkout,LIST,JSON.stringify({...real,rows:[{path:"area/🧪️tests/banned.test.ts",reason:{en:"invented ban",de:"erfundenes Verbot"},allowed:"never"}]}));
 for(const suite of [{id:"mixed",budgetMs:60000,typecheck:"none",files:["area/🧪️tests/banned.test.ts","area/🧪️tests/free.test.ts"]},{id:"mixed",budgetMs:60000,typecheck:"none",trees:["area"],testNamePattern:"t"}]){
  rmSync(join(checkout,"free.ran"),{force:true});
  const run=spawnSync(process.execPath,["-e",suiteChild(checkout,suite)],{cwd:root,encoding:"utf8",timeout:110000});
  expect(run.status,run.stderr).toBe(TEST_FILE_BANNED_EXIT_V1);
  expect([existsSync(join(checkout,"free.ran")),existsSync(join(checkout,"banned.ran"))],run.stderr).toEqual([true,false]);
  expect(run.stdout+run.stderr).toContain("suite mixed contains area/🧪️tests/banned.test.ts");
  const last=run.stderr.trimEnd().split("\n").slice(-2);
  expect(last[0]).toContain("NOT RUN BY THE BAN LIST: area/🧪️tests/banned.test.ts. The other 1 file(s) passed. Exit code "+TEST_FILE_BANNED_EXIT_V1);
  expect(last[1]).toContain("VON DER VERBOTSLISTE NICHT AUSGEFÜHRT: area/🧪️tests/banned.test.ts. Die übrigen 1 Datei(en) haben bestanden.");
 }
}),300000);

test("no production file of the library starts a suite past the guard",()=>{
 const library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
 for(const [file,through] of [["⚡️caching/📜️script.ts","🚫️banned/🗂️suite/🟦️.ts"],["🏗️build/🗂️suites/📜️script.ts","🚫️banned/🗂️suite/🟦️.ts"],["🏗️build/🗂️suites/🌐️workspace/🟦️.ts","🚫️banned/🗂️suite/🟦️.ts"]] as const){
  const text=readFileSync(join(library,file),"utf8");
  expect(text,file).toContain("runProcessTestSuiteV1");
  expect(text,file).toContain(through);
  expect(/runProcessTestSuiteV1[^;\n]*\}\s*=\s*await import\("[^"]*🏃️process[^"]*"\)|import\s*\{[^}]*runProcessTestSuiteV1[^}]*\}\s*from\s*"[^"]*🏃️process/.test(text),file).toBe(false);
 }
 const found=spawnSync("python3",["-I","-c","import os,sys\nfor r,d,f in os.walk(sys.argv[1]):\n d[:]=[x for x in d if x not in ('node_modules','🧪️tests','target','dist')]\n for n in f:\n  p=os.path.join(r,n)\n  if n.endswith('.ts') and 'runProcessTestSuiteV1(' in open(p,encoding='utf-8').read(): print(os.path.relpath(p,sys.argv[1]).replace(os.sep,'/'))",library],{encoding:"utf8"});
 expect(found.stdout.split("\n").filter(Boolean).sort()).toEqual(["⚡️caching/📜️script.ts","🏗️build/🔬️test-file/🏃️run/🟦️.ts","🏗️build/🗂️suites/📜️script.ts","🏗️build/🗂️suites/🌐️workspace/🟦️.ts"].sort());
});

