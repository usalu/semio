/** ⚖️ Laws of `reach.ts` on invented files. Run: node --test reach.test.ts */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {after,test} from "node:test";
import {fileURLToPath} from "node:url";
import {reachV1} from "./reach.ts";

const folder=mkdtempSync(join(tmpdir(),"reach-law-"));
after(()=>rmSync(folder,{recursive:true,force:true}));
const reason={en:"invented",de:"erfunden"};
let count=0;

const markers={
 markers:[
  {kind:"image",file:"real.ts",name:"openImage",reason},
  {kind:"cargo",file:"real.ts",name:"build",unless:{argument:0,key:"port"},reason},
  {kind:"image",program:"hdiutil",harmless:["info"],reason},
  {kind:"home",module:"os",name:"homedir",reason},
 ],
 spawners:[{file:"runner.ts",name:"runCommand",program:0,args:1}],
 namers:[],
};
const base={
 "real.ts":"export function openImage(){}\nexport function build(options){}\nexport function harmless(){}\n",
 "runner.ts":"import {spawn} from 'node:child_process';\nexport function runCommand(program,args){return spawn(program,args);}\n",
};

/** 🧫️ One invented repository; the answer for its `t.test.ts`. */
function ask(files:Record<string,string>){
 const root=join(folder,String(++count));
 for(const [name,code] of Object.entries({...base,"markers.json":JSON.stringify(markers),...files})){mkdirSync(dirname(join(root,name)),{recursive:true});writeFileSync(join(root,name),code);}
 return reachV1([join(root,"t.test.ts")],{root,markers:join(root,"markers.json")})[0]!;
}
const verdict=(files:Record<string,string>)=>ask(files).verdict;
const only=(code:string,extra:Record<string,string>={})=>verdict({"t.test.ts":code,...extra});

test("a direct call reaches, with its chain",()=>{
 const found=ask({"t.test.ts":"import {openImage} from './real.ts';\ntest('a',()=>openImage());"});
 assert.equal(found.verdict,"reaches");
 assert.deepEqual(found.hits[0]!.chain,["t.test.ts","real.ts:1 openImage"]);
});

test("a call through two modules reaches",()=>{
 const found=ask({
  "t.test.ts":"import {a} from './a.ts';\ntest('a',()=>a());",
  "a.ts":"import {b} from './b.ts';\nexport function a(){b();}",
  "b.ts":"import {openImage} from './real.ts';\nexport const b=()=>openImage();",
 });
 assert.equal(found.verdict,"reaches");
 assert.equal(found.hits[0]!.chain.length,4);
});

test("a re-export, a namespace and a package name are followed",()=>{
 const extra={"index.ts":"export * from './real.ts';\nexport {openImage as other} from './real.ts';"};
 assert.equal(only("import {other} from './index.ts';\nother();",extra),"reaches");
 assert.equal(only("import * as all from './index.ts';\nall.openImage();",extra),"reaches");
 assert.equal(only("import {openImage} from '@semio-tech/p/store';\nopenImage();",{
  "package.json":JSON.stringify({workspaces:["p"]}),
  "p/package.json":JSON.stringify({name:"@semio-tech/p",exports:{"./store":"../real.ts"}}),
 }),"reaches");
});

test("imported but never called is clear",()=>{
 const extra={"a.ts":"import {openImage} from './real.ts';\nexport function used(){}\nexport function unused(){openImage();}"};
 assert.equal(only("import {openImage} from './real.ts';\nimport {used} from './a.ts';\nused();",extra),"clear");
});

test("a replaced port is clear, a default port reaches",()=>{
 const extra={"a.ts":"import {openImage} from './real.ts';\nconst ports={open:openImage,wait:()=>{}};\nexport function a(given=ports){given.open();}\nexport function b(options={}){const open=options.open??openImage;open();}\nexport function c(options={}){({...ports,...options}).open();}\nexport function d({open=openImage}={}){open();}"};
 for(const call of ["a({open:()=>{}})","b({open:()=>{}})","c({open:()=>{}})","d({open:()=>{}})"])assert.equal(only(`import {a,b,c,d} from './a.ts';\n${call};`,extra),"clear",call);
 for(const call of ["a()","b()","b({})","c()","c({wait:()=>{}})","d()"])assert.equal(only(`import {a,b,c,d} from './a.ts';\n${call};`,extra),"reaches",call);
});

test("a port that cannot be decided is said",()=>{
 const extra={"a.ts":"import {openImage} from './real.ts';\nexport function b(options={}){const open=options.open??openImage;open();}"};
 assert.equal(only("import {b} from './a.ts';\nimport {given} from './g.ts';\nb(given());",{...extra,"g.ts":"export function given(){return globalThis.x;}"}),"cannot");
 assert.equal(only("import {build} from './real.ts';\nbuild({port:{}});"),"clear");
 assert.equal(only("import {build} from './real.ts';\nbuild({});"),"reaches");
});

test("a dynamic import with a literal is followed",()=>{
 assert.equal(only("const {openImage}=await import('./real.ts');\nopenImage();"),"reaches");
 assert.equal(only("const real=await import('./real.ts');\nreal.harmless();"),"clear");
});

test("a lost trail is never clear",()=>{
 for(const code of [
  "const name=process.env.M;\nawait import(name);",
  "import {a} from './gone.ts';\na();",
  "import {spawnSync} from 'node:child_process';\nspawnSync(process.env.TOOL,[]);",
  "import {spawnSync} from 'node:child_process';\nspawnSync('sh',['run.sh']);",
  "import {runCommand} from './runner.ts';\nrunCommand(process.env.TOOL,[]);",
  "import {spawnSync} from 'node:child_process';\nspawnSync(process.execPath,[process.argv[2]]);",
 ])assert.equal(only(code),"cannot",code);
});

test("a cycle ends",()=>{
 const extra={"a.ts":"import {b} from './b.ts';\nexport function a(n){b(n);}\nexport * from './b.ts';","b.ts":"import {a} from './a.ts';\nexport function b(n){a(n);}\nexport * from './a.ts';"};
 assert.equal(only("import {a,missing} from './a.ts';\na(1);",extra),"clear");
});

test("programs count by name and verb, through runners and wrappers",()=>{
 assert.equal(only("import {spawnSync} from 'node:child_process';\nspawnSync('/usr/bin/hdiutil',['attach','x']);"),"reaches");
 assert.equal(only("import {spawnSync} from 'node:child_process';\nspawnSync('hdiutil',['info','-plist']);"),"clear");
 assert.equal(only("import {runCommand} from './runner.ts';\nconst tool='hdiutil';\nconst run=(p)=>runCommand(p,['create']);\nrun(tool);"),"reaches");
 assert.equal(only("import {runCommand} from './runner.ts';\nrunCommand('git',['status']);"),"clear");
 assert.equal(only("import {a} from './a.ts';\na();",{"a.ts":"import {runCommand} from './runner.ts';\nexport function a(ports={run:runCommand}){ports.run('hdiutil',['attach']);}"}),"reaches");
 assert.equal(only("import {a} from './a.ts';\na({run:()=>{}});",{"a.ts":"import {runCommand} from './runner.ts';\nexport function a(ports={run:runCommand}){ports.run('hdiutil',['attach']);}"}),"clear");
});

test("a child script of the test is followed",()=>{
 const spawn="import {spawnSync} from 'node:child_process';\nimport {join} from 'node:path';\nspawnSync(process.execPath,[join(import.meta.dirname,'child.ts')]);";
 assert.equal(only(spawn,{"child.ts":"import {openImage} from './real.ts';\nopenImage();"}),"reaches");
 assert.equal(only(spawn,{"child.ts":"export const x=1;"}),"clear");
});

test("what a table filled at module load holds cannot be decided, once it is read",()=>{
 const extra={"table.ts":"const rows=new Map();\nexport function add(id,row){rows.set(id,row);}\nexport function get(id){return rows.get(id);}","plug.ts":"import {add} from './table.ts';\nimport {openImage} from './real.ts';\nadd('a',{open:openImage});"};
 assert.equal(only("import './plug.ts';",extra),"clear");
 assert.equal(only("import './plug.ts';\nimport {get} from './table.ts';\nget('a').open();",extra),"cannot");
});

test("the account home is seen",()=>{
 assert.equal(only("import {homedir} from 'node:os';\nhomedir();"),"reaches");
});

test("the command line answers a run script with its exit code and both languages",()=>{
 const tool=join(dirname(fileURLToPath(import.meta.url)),"reach.ts"),root=join(folder,"cli");
 mkdirSync(root,{recursive:true});
 writeFileSync(join(root,"markers.json"),JSON.stringify(markers));
 writeFileSync(join(root,"real.ts"),base["real.ts"]);
 const run=(code:string)=>{writeFileSync(join(root,"t.test.ts"),code);return spawnSync(process.execPath,[tool,`--root=${root}`,`--markers=${join(root,"markers.json")}`,join(root,"t.test.ts")],{encoding:"utf8"});};
 assert.equal(run("export const x=1;").status,0);
 assert.equal(run("await import(process.env.M);").status,2);
 const reaching=run("import {openImage} from './real.ts';\nopenImage();");
 assert.equal(reaching.status,1);
 assert.match(reaching.stdout,/reaches \/ erreicht/);
});

test("functions only stored while a module loads are not called",()=>{
 const extra={"a.ts":"import {openImage} from './real.ts';\nconst ports=Object.freeze({open:()=>openImage(),wait:()=>{}});\nexport function idle(){ports.wait();}\nexport function busy(){ports.open();}"};
 assert.equal(only("import {idle} from './a.ts';\nidle();",extra),"clear");
 assert.equal(only("import {busy} from './a.ts';\nbusy();",extra),"reaches");
});

test("of a registered object only the members that are asked for run",()=>{
 const extra={"table.ts":"const rows=new Map();\nexport function add(id,row){rows.set(id,row);}\nexport function get(id){return rows.get(id);}","plug.ts":"import {add} from './table.ts';\nimport {openImage} from './real.ts';\nadd('a',{open:()=>openImage(),name:()=>'a'});\nexport const ready=true;"};
 assert.equal(only("import './plug.ts';\nimport {get} from './table.ts';\nget('a').name();",extra),"clear");
 assert.equal(only("import './plug.ts';\nimport {get} from './table.ts';\nget('a').open();",extra),"cannot");
});

test("a module behind a promise, data that names a program and a start a person has read",()=>{
 assert.equal(only("await import('./real.ts').then((real)=>real.openImage());"),"reaches");
 assert.equal(only("await import('./real.ts').then((real)=>real.harmless()).catch(()=>{});"),"clear");
 const spawn="import {spawnSync} from 'node:child_process';\nimport data from './data.json' with {type:'json'};\nspawnSync(data.program,data.arguments);";
 assert.equal(only(spawn,{"data.json":JSON.stringify({program:"/usr/bin/hdiutil",arguments:["attach"]})}),"reaches");
 assert.equal(only(spawn,{"data.json":JSON.stringify({program:"/usr/sbin/sysctl",arguments:["-n"]})}),"clear");
 const probe={"a.ts":"import {spawnSync} from 'node:child_process';\nexport const probe={run:(tool)=>spawnSync(tool,[])};","markers.json":JSON.stringify({...markers,read:[{file:"a.ts",name:"probe",reason}]})};
 assert.equal(only("import {probe} from './a.ts';\nprobe.run(process.env.X);",probe),"clear");
});

test("a function taken from a dynamic import and only passed on is used",()=>{
 assert.equal(only("const {openImage}=await import('./real.ts');\nrun(openImage);"),"reaches");
 assert.equal(only("await import('./real.ts').then(({openImage})=>openImage());"),"reaches");
 assert.equal(only("const real=await import('./real.ts');\nrun(real);"),"cannot");
});

test("a type question, a main guard of a loaded module and a condition of a marker",()=>{
 assert.equal(only("import {openImage} from './real.ts';\nexpect(typeof openImage).toBe('function');"),"clear");
 const guarded={"a.ts":"import {openImage} from './real.ts';\nif(import.meta.main)openImage();\nexport const a=1;"};
 assert.equal(only("import './a.ts';",guarded),"clear");
 assert.equal(only("import {spawnSync} from 'node:child_process';\nimport {join} from 'node:path';\nspawnSync(process.execPath,[join(import.meta.dirname,'a.ts')]);",guarded),"reaches");
 const conditional=JSON.stringify({...markers,markers:[{kind:"image",file:"real.ts",name:"openImage",reason,when:reason}]});
 assert.equal(only("import {openImage} from './real.ts';\nopenImage();",{"markers.json":conditional}),"cannot");
});

test("a harness that loads product functions runs them without the replaced names",()=>{
 const files={"markers.json":JSON.stringify({...markers,loaders:[{file:"load.ts",name:"load",module:0,names:1,ports:2}]}),"load.ts":"export function load(url,names,ports){return new Function(url)();}","p.ts":"import {openImage} from './real.ts';\nexport function a(){openImage();}\nexport function b(){}"};
 const run=(names:string,ports:string)=>only(`import {load} from './load.ts';\nload(new URL('./p.ts',import.meta.url),${names},${ports});`,files);
 assert.equal(run("['a']","{}"),"reaches");
 assert.equal(run("['a']","{openImage:()=>{}}"),"clear");
 assert.equal(run("['b']","{}"),"clear");
});

test("modules imported together are only used where they are called",()=>{
 const code=(use:string)=>`const [a,b]=await Promise.all([import('./real.ts'),import('./runner.ts')]);\n${use}`;
 assert.equal(only(code("expect(typeof a.openImage).toBe('function');a.harmless();")),"clear");
 assert.equal(only(code("a.openImage();")),"reaches");
});
