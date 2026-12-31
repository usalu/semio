/** 🧊️ Contract: a landing runs from one image of its own tool. The closure and its digest agree with an independent Python reading and with the TypeScript compiler's own import scanner; a capture settles on a tree that moves under it; a module that does not parse is waited for, bounded; and a real process that was started before a peer removed an export, truncated a policy and deleted a module still finishes on what it captured, while the next process sees the edit.
 * @see ../🟦️.ts
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,parse} from "node:path";
import {fileURLToPath} from "node:url";
import ts from "typescript";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import {landSpecifiersV1} from "../../🔭️scan/🟦️.ts";
import {landImageBuildV1,landImageDigestV1,landImageInstallV1,landImageTextV1,landImageToolRootV1,runLandImagedV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type CaseV1=Readonly<{name:string;entry:string;files:Record<string,string>;closure:string[]}>;
const cases=fixture.cases as unknown as readonly CaseV1[];

const here=dirname(fileURLToPath(import.meta.url)),oracle=join(here,"🐍️.py"),child=join(here,"🏃️child.ts"),fixtureFile=join(here,"🔣️.json");
const temporary:string[]=[];
const materialize=(files:Readonly<Record<string,string>>,base?:string):string=>{
 const root=base??realpathSync(mkdtempSync(join(tmpdir(),"semio-image-")));
 if(base===undefined)temporary.push(root);
 for(const [path,text] of Object.entries(files)){const target=join(root,path);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,text);}
 return root;
};
const python=(file:string=fixtureFile):Record<string,{closure:string[];digest:string}>=>{
 const run=spawnSync("python3",["-I",oracle,file],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return Object.fromEntries((JSON.parse(run.stdout) as {name:string;closure:string[];digest:string}[]).map(row=>[row.name,row]));
};
const oracleOf=(files:Readonly<Record<string,string>>,entry:string):Readonly<{closure:string[];digest:string}>=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-image-oracle-")));
 temporary.push(directory);
 const file=join(directory,"case.json");
 writeFileSync(file,JSON.stringify({version:1,root:"🧰️framework",cases:[{name:"c",entry,files,closure:[]}]}));
 return python(file).c!;
};
const ajv=new Ajv({strict:false,allowUnionTypes:true});

test("the policy and the fixture answer their schema, and every notice is bilingual",()=>{
 expect(ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Policy"})(policy)).toBe(true);
 expect(ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Fixture"})(fixture)).toBe(true);
 for(const [key,row] of Object.entries(policy.texts)){
  expect(row.en,key).not.toBe(row.de);
  const line=landImageTextV1(policy,key as keyof typeof policy.texts,{digest:"d",files:1,mebibytes:"1.0",seconds:"1.0",attempts:1,count:1,path:"p",message:"m"});
  expect(line,key).toContain(" | ");
  expect(line,key).not.toMatch(/\{\w+\}/u);
 }
});

test("the closure and its digest of every case equal the expectation, the independent Python reading and the digest of its own rows",()=>{
 const expected=python();
 for(const row of cases){
  const root=materialize(row.files),{image}=landImageBuildV1({root,entries:[join(root,row.entry)]});
  expect(image.files.map(file=>file.path),row.name).toEqual(row.closure);
  expect(image.files.map(file=>file.path),row.name).toEqual(expected[row.name]!.closure);
  expect(image.digest,row.name).toBe(expected[row.name]!.digest);
  expect(image.digest,row.name).toBe(landImageDigestV1(image.files));
  expect(image.settled).toBe(true);expect(image.attempts).toBe(1);expect(image.broken).toEqual([]);
 }
});

test("the specifiers of every fixture source equal the ones the TypeScript compiler reads",()=>{
 for(const row of cases)for(const [path,text] of Object.entries(row.files)){
  if(!/\.(?:ts|js)$/u.test(path))continue;
  const library=ts.preProcessFile(text,true,true).importedFiles.map(file=>file.fileName).filter(name=>name.startsWith(".")).sort(),own=[...new Set(landSpecifiersV1(text,true).filter(name=>name.startsWith(".")))].sort();
  expect(own,row.name+" "+path).toEqual(library);
 }
});

test("a tree that moves under a pass is read again until two passes agree, and the digest names the final bytes",()=>{
 const files={"🧰️framework/a.ts":'import "./b.ts";\nimport "./c.ts";\n',"🧰️framework/b.ts":"export const b=1;\n","🧰️framework/c.ts":"export const c=1;\n"};
 const root=materialize(files);
 let moved=false;
 const syntax=(text:string):undefined=>{
  if(!moved&&text.includes("const b=")){moved=true;writeFileSync(join(root,"🧰️framework/c.ts"),"export const c=2;\n");}
  return undefined;
 };
 const {image}=landImageBuildV1({root,entries:[join(root,"🧰️framework/a.ts")],ports:{syntax}});
 expect(moved).toBe(true);expect(image.settled).toBe(true);expect(image.attempts).toBe(2);
 expect(image.digest).toBe(oracleOf({...files,"🧰️framework/c.ts":"export const c=2;\n"},"🧰️framework/a.ts").digest);
});

test("a module that does not parse is waited for, bounded, then the landing goes on with it and says so in both languages",async()=>{
 const root=materialize({"🧰️framework/a.ts":'import "./b.ts";\n',"🧰️framework/b.ts":"export const b=1;\n"}),entry=join(root,"🧰️framework/a.ts");
 let clock=0,calls=0;const lines:string[]=[],now=():number=>clock,sleep=async(milliseconds:number):Promise<void>=>{clock+=milliseconds;calls++;if(calls===3)writeFileSync(join(root,"🧰️framework/b.ts"),"export const b=3;\n");};
 const broken=(text:string):string|undefined=>text.includes("const b=1")?"Unexpected token":undefined;
 const healed=await landImageInstallV1({root,entries:[entry],ports:{now,sleep,syntax:broken,notice:line=>lines.push(line)}});
 expect(healed.image.broken).toEqual([]);expect(calls).toBe(3);
 expect(lines.filter(line=>line.includes("do not parse")||line.includes("lassen sich nicht lesen")).length).toBe(1);
 expect(lines.at(-1)).toContain("Werkzeug-Abbild");
 healed.dispose();
 clock=0;lines.length=0;writeFileSync(join(root,"🧰️framework/b.ts"),"export const b=1;\n");
 const stuck=await landImageInstallV1({root,entries:[entry],ports:{now,sleep:async milliseconds=>{clock+=milliseconds;},syntax:broken,notice:line=>lines.push(line)}});
 expect(stuck.image.broken.map(row=>row.path)).toEqual(["🧰️framework/b.ts"]);
 expect(clock).toBeGreaterThanOrEqual(policy.capture.brokenWaitMilliseconds);
 expect(lines.some(line=>line.includes("still do not parse")&&line.includes("noch immer nicht"))).toBe(true);
 stuck.dispose();
});

test("the tool root of a module is the nearest ancestor that holds the first root of the policy",()=>{
 const root=materialize({"🧰️framework/x/y/z.ts":"export {};\n"});
 expect(landImageToolRootV1(join(root,"🧰️framework/x/y/z.ts"))).toBe(root);
 expect(()=>landImageToolRootV1(join(parse(root).root,"semio-nowhere-"+process.pid,"f.ts"))).toThrow("tool-root-not-found-for");
});

const lazyCommand=`export const lazy={late:()=>import("./late.ts"),policy:()=>import("./policy.json",{with:{type:"json"}}),gone:()=>import("./gone.ts")};
import {existsSync} from "node:fs";
export async function runLandCliV1(_root:string,args:readonly string[]):Promise<number>{
 console.log(JSON.stringify({started:true}));
 while(!existsSync(args[1]!))await new Promise(accept=>setTimeout(accept,20));
 const attempt=async<T>(work:()=>Promise<T>):Promise<unknown>=>{try{return await work();}catch(error){return {error:String(error)};}};
 const late=await attempt(async()=>({value:(await lazy.late()).value})),policy=await attempt(async()=>({value:(await lazy.policy()).default.v})),gone=await attempt(async()=>({value:(await lazy.gone()).gone}));
 console.log(JSON.stringify({late,policy,gone}));
 return 0;
}
`;
const lazyFiles=(value:number,policyText:string,gone:boolean):Record<string,string>=>({
 "🧰️framework/command.ts":lazyCommand,"🧰️framework/late.ts":`export const value=${value};\n`,"🧰️framework/policy.json":policyText,...gone?{"🧰️framework/gone.ts":"export const gone=7;\n"}:{}
});

type ChildV1=Readonly<{lines:Record<string,unknown>[];started:Promise<void>;done:Promise<Readonly<{code:number|null;stderr:string}>>}>;
const launch=(args:readonly string[]):ChildV1=>{
 const process_=spawn(process.execPath,args,{stdio:["ignore","pipe","pipe"]}),lines:Record<string,unknown>[]=[];
 let buffer="",stderr="",begin:()=>void=()=>{};
 const started=new Promise<void>(accept=>{begin=accept;});
 process_.stdout.on("data",(chunk:Buffer)=>{
  buffer+=chunk.toString();
  for(let at=buffer.indexOf("\n");at>=0;at=buffer.indexOf("\n")){const line=buffer.slice(0,at);buffer=buffer.slice(at+1);try{const row=JSON.parse(line) as Record<string,unknown>;lines.push(row);if(row.started===true)begin();}catch{}}
 });
 process_.stderr.on("data",(chunk:Buffer)=>{stderr+=chunk.toString();});
 const done=new Promise<Readonly<{code:number|null;stderr:string}>>(accept=>{process_.on("close",code=>{begin();accept({code,stderr});});});
 return {lines,started,done};
};

test("a peer removing an export, truncating a policy and deleting a module in the middle of a landing does not reach it; the next landing sees the edit and then the repair",async()=>{
 const original=lazyFiles(1,'{"v":1}\n',true),root=materialize(original),entry=join(root,"🧰️framework/command.ts"),go=join(root,"go");
 const first=launch([child,"install",root,entry,go]);
 await first.started;
 const expected=oracleOf(original,"🧰️framework/command.ts");
 expect(first.lines[0]!.digest).toBe(expected.digest);
 expect(first.lines[0]!.files).toEqual(expected.closure);
 writeFileSync(join(root,"🧰️framework/late.ts"),'export const value=2;\nthrow new Error("half edit");\n');
 writeFileSync(join(root,"🧰️framework/policy.json"),'{"v"');
 rmSync(join(root,"🧰️framework/gone.ts"));
 writeFileSync(go,"go");
 const ended=await first.done;
 expect(ended.code).toBe(0);
 const inFlight=first.lines.at(-1)!;
 expect(inFlight.late).toEqual({value:1});expect(inFlight.policy).toEqual({value:1});expect(inFlight.gone).toEqual({value:7});expect(inFlight.unseen).toEqual([]);
 const next=launch([child,"install-now",root,entry,go]);
 await next.done;
 const seen=next.lines.at(-1)!;
 expect(JSON.stringify(seen.late)).toContain("half edit");expect(JSON.stringify(seen.policy)).toContain("rror");expect(JSON.stringify(seen.gone)).toContain("gone.ts");
 for(const [path,text] of Object.entries(lazyFiles(3,'{"v":3}\n',true)))writeFileSync(join(root,path),text);
 const repaired=launch([child,"install",root,entry,go]);
 await repaired.done;
 const fixed=repaired.lines.at(-1)!;
 expect(fixed.late).toEqual({value:3});expect(fixed.policy).toEqual({value:3});expect(fixed.gone).toEqual({value:7});
},60000);

test("the landing entry captures before it loads the command, serves its lazy imports from the capture and names the image in both languages",async()=>{
 const original=lazyFiles(5,'{"v":5}\n',true),root=materialize(original),entry=join(root,"🧰️framework/command.ts"),go=join(root,"go-run");
 const landing=launch([child,"run",root,entry,go]);
 await landing.started;
 writeFileSync(join(root,"🧰️framework/late.ts"),'export const value=6;\nexport const removed=true;\nthrow new Error("half edit");\n');
 writeFileSync(join(root,"🧰️framework/policy.json"),'');
 rmSync(join(root,"🧰️framework/gone.ts"));
 writeFileSync(go,"go");
 const ended=await landing.done,result=landing.lines.at(-1)!;
 expect(ended.code).toBe(0);
 expect(result).toEqual({late:{value:5},policy:{value:5},gone:{value:7}});
 const expected=oracleOf(original,"🧰️framework/command.ts");
 expect(ended.stderr).toContain("tool image "+expected.digest.slice(0,12));
 expect(ended.stderr).toContain("Werkzeug-Abbild "+expected.digest.slice(0,12));
 const captured=ended.stderr.indexOf("tool image "+expected.digest.slice(0,12)),importing=ended.stderr.indexOf("importing sealed command"),invoking=ended.stderr.indexOf("invoking sealed command");expect(importing).toBeGreaterThan(captured);expect(invoking).toBeGreaterThan(importing);
},60000);

test("short commands run from the live tree without a capture",async()=>{
 const root=materialize(lazyFiles(1,'{"v":1}\n',true)),entry=join(root,"🧰️framework/command.ts"),go=join(root,"go-short");
 writeFileSync(go,"go");
 const shortRun=launch([child,"short",root,entry,go]);
 const ended=await shortRun.done;
 expect(ended.code).toBe(0);expect(ended.stderr).toBe("");
 expect(shortRun.lines.at(-1)).toEqual({late:{value:1},policy:{value:1},gone:{value:7}});
},60000);

test("every word of the policy that lands nothing answers without an image, and a landing takes one",async()=>{
 const root=materialize({"🧰️framework/command.ts":"export const runLandCliV1=async(_root:string,args:readonly string[])=>args.length;\n"}),entry=join(root,"🧰️framework/command.ts");
 for(const [word,captures] of [["checkout",false],["delete",false],["status",false],["change",false],["apply",true]] as const){
  const told:string[]=[];
  expect(await runLandImagedV1(entry,root,["--language=en",word,"x"],{},undefined,{notice:line=>{told.push(line);}})).toBe(3);
  expect([word,told.length>0]).toEqual([word,captures]);
 }
});

afterAll(()=>{for(const path of temporary)rmSync(path,{recursive:true,force:true});});
