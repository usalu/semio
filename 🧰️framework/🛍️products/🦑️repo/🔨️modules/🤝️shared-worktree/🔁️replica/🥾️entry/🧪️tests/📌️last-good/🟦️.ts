/** 📌️ The boot stage keeps the last good code and falls back to it, never to an older sealed code: code that ran for the keep time is copied to `<entry>/last-good`; when the worktree code then fails to start, that copy runs, the state names a bilingual finding, and an older seal is not tried.
 * @see ../../🟨️.mjs `keepLastGoodV1` */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {closureRowsV1,limitsV1,relativeImportsV1,runBootV1,sealedMissingImportsV1} from "../../🟨️.mjs";
import imports from "../🧫️fixtures/🕳️imports.json";

const relative="m",sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const limits={...limitsV1({}),earlyMs:300,readyMs:5000,graceMs:2000,pollMs:20,backoffMs:40,backoffMaxMs:200,refuseMs:60_000,lastGoodMs:400};
const supervisor=(label:string)=>`import {appendFileSync,mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT;\nmkdirSync(join(root,".cache","f","boot"),{recursive:true});\nappendFileSync(join(root,"runs.txt"),"${label}:"+process.env.SEMIO_FLEET_BOOT_SOURCE+"\\n");\nwriteFileSync(join(root,".cache","f","boot","ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nprocess.on("SIGTERM",()=>{process.exit(0);});\nsetInterval(()=>{},1000);\n`;
const put=(base:string,text:string)=>{const file=join(base,relative,"🔁️replica","🛟️supervisor","🟦️.ts");mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);return file;};
const until=async(check:()=>boolean,milliseconds=15_000)=>{const end=Date.now()+milliseconds;while(!check()&&Date.now()<end)await new Promise(done=>setTimeout(done,20));};
const start=(root:string,entry:string)=>{const controller=new AbortController(),lines:string[]=[],finished=runBootV1({entry,worktree:root,moduleRel:relative,storeRoot:()=>undefined,environment:{...process.env},limits,args:["run"],say:line=>lines.push(line)},controller.signal);return{controller,lines,finished};};
const runs=(root:string)=>existsSync(join(root,"runs.txt"))?readFileSync(join(root,"runs.txt"),"utf8").split("\n").filter(Boolean):[];

test("code that ran for the keep time becomes the last good code; when the worktree code then fails, it runs instead of an older seal, with a named bilingual finding",async()=>{
 const base=mkdtempSync(join(tmpdir(),"last-good-")),root=join(base,"wt"),entry=join(base,"entry");
 mkdirSync(entry,{recursive:true});
 const seal=join(entry,"code",sha("old"));put(join(seal,"files"),supervisor("old-seal"));
 writeFileSync(join(seal,"sealed.json"),JSON.stringify({version:1,digest:sha("old"),createdMs:1,moduleRoot:relative,files:[{path:`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,bytes:1,sha256:sha(supervisor("old-seal"))}]}));
 put(root,supervisor("good"));
 try{
  const first=start(root,entry);
  await until(()=>existsSync(join(entry,"last-good","sealed.json")));
  expect(existsSync(join(entry,"last-good","sealed.json"))).toBe(true);
  first.controller.abort();await first.finished;
  put(root,"process.exit(70);\n");
  const second=start(root,entry);
  await until(()=>runs(root).some(line=>line.startsWith("good:last-good")));
  expect(runs(root).some(line=>line.startsWith("old-seal"))).toBe(false);
  const state=JSON.parse(readFileSync(join(entry,"state.json"),"utf8"));
  expect(state.source).toBe("last-good");expect(state.finding.code).toBe("worktree-code-fallback");
  expect(state.finding.en).toContain("last good code");expect(state.finding.de).toContain("zuletzt gute Code");
  second.controller.abort();await second.finished;
 }finally{rmSync(base,{recursive:true,force:true});}
},30_000);

test("without a last good code the former order stays: the newest intact seal runs",async()=>{
 const base=mkdtempSync(join(tmpdir(),"no-last-good-")),root=join(base,"wt"),entry=join(base,"entry");
 mkdirSync(entry,{recursive:true});
 const seal=join(entry,"code",sha("old"));put(join(seal,"files"),supervisor("old-seal"));
 writeFileSync(join(seal,"sealed.json"),JSON.stringify({version:1,digest:sha("old"),createdMs:1,moduleRoot:relative,files:[{path:`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,bytes:1,sha256:sha(supervisor("old-seal"))}]}));
 put(root,"process.exit(70);\n");
 try{
  const run=start(root,entry);
  await until(()=>runs(root).some(line=>line.startsWith("old-seal")));
  expect(runs(root).some(line=>line.startsWith("old-seal:snapshot"))).toBe(true);
  run.controller.abort();await run.finished;
 }finally{rmSync(base,{recursive:true,force:true});}
},30_000);

const sealed=(directory:string,paths:Record<string,string>,createdMs:number,digest:string)=>{
 const rows=Object.entries(paths).map(([path,text])=>{const file=join(directory,"files",...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);return {path,bytes:text.length,sha256:sha(text)};});
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs,moduleRoot:relative,files:rows}));
};

test("the last good code holds every source of the module and what they import, not only the supervisor file that loads the replica by a computed path",async()=>{
  const base=mkdtempSync(join(tmpdir(),"closure-")),root=join(base,"wt"),entry=join(base,"entry");
 try{
  const files:Record<string,string>={[`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`]:"await import(join(base,'x'));\n",[`${relative}/🔁️replica/⌨️command/🟦️.ts`]:"import {a} from \"../🟦️.ts\";\nimport {o} from \"../../../outside/🟦️.ts\";\nimport type {T} from \"./missing-type.ts\";\n",[`${relative}/🔁️replica/🟦️.ts`]:"import data from \"./🧬️schema/🔣️.json\" with {type:\"json\"};\n",[`${relative}/🔁️replica/🧬️schema/🔣️.json`]:"{}",[`${relative}/🔁️replica/🧪️tests/🟦️.ts`]:"test",["outside/🟦️.ts"]:"export const o=1;\n"};
  for(const [path,text] of Object.entries(files)){const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  const script=join(root,relative,"🔁️replica","🛟️supervisor","🟦️.ts");
  const rows=closureRowsV1(root,relative,script).map(row=>row.path);
  expect(rows).toEqual([`${relative}/🔁️replica/⌨️command/🟦️.ts`,`${relative}/🔁️replica/🧬️schema/🔣️.json`,`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,`${relative}/🔁️replica/🟦️.ts`,"outside/🟦️.ts"].sort((left,right)=>left<right?-1:1));
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a last good code that does not start does not end the ladder: the sealed codes below it are tried, and a sealed code whose static import is not in the seal is skipped without a run",async()=>{
 const base=mkdtempSync(join(tmpdir(),"good-broken-")),root=join(base,"wt"),entry=join(base,"entry"),path=`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`;
 mkdirSync(entry,{recursive:true});
 sealed(join(entry,"last-good"),{[path]:"process.exit(70);\n"},5,sha("good"));
 sealed(join(entry,"code",sha("incomplete")),{[path]:`import {x} from "./🧯️absent/🟦️.ts";\n${supervisor("incomplete")}`},4,sha("incomplete"));
 sealed(join(entry,"code",sha("whole")),{[path]:supervisor("whole")},3,sha("whole"));
 put(root,"process.exit(70);\n");
 try{
  const run=start(root,entry);
  await until(()=>runs(root).some(line=>line.startsWith("whole")));
  expect(runs(root).some(line=>line.startsWith("incomplete"))).toBe(false);
  expect(runs(root).some(line=>line.startsWith("whole:snapshot"))).toBe(true);
  expect(run.lines.join("\n")).toContain("is incomplete");expect(run.lines.join("\n")).toContain("ist unvollständig");
  run.controller.abort();await run.finished;
 }finally{rmSync(base,{recursive:true,force:true});}
},30_000);

test("the relative imports of a source text are the cases of the language-agnostic fixture, and an independent Python oracle agrees",()=>{
 for(const row of imports.relativeImports)expect(relativeImportsV1(row.text),row.name).toEqual(row.expected);
 const run=Bun.spawnSync(["python3","-I",join(import.meta.dir,"..","🐍️oracle","🕳️imports.py")]);
 expect(run.exitCode).toBe(0);
 expect(JSON.parse(run.stdout.toString())).toEqual(imports.relativeImports.map(row=>row.expected));
 expect(sealedMissingImportsV1(join(tmpdir(),"nowhere-"+process.pid))).toEqual([]);
});

test("the relative import fixture agrees with the TypeScript parser",async()=>{
 const ts=await import("typescript");
 for(const row of imports.relativeImports){
  const source=ts.createSourceFile("fixture.ts",row.text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
  const staticImports:{path:string;static:boolean}[]=[],dynamicImports:{path:string;static:boolean}[]=[];
  for(const node of source.statements){
   if(ts.isImportDeclaration(node)&&!node.importClause?.isTypeOnly&&ts.isStringLiteral(node.moduleSpecifier)){
    const path=node.moduleSpecifier.text;if(path.startsWith("./")||path.startsWith("../"))staticImports.push({path,static:true});
   }else if(ts.isExportDeclaration(node)&&!node.isTypeOnly&&node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier)){
    const path=node.moduleSpecifier.text;if(path.startsWith("./")||path.startsWith("../"))staticImports.push({path,static:true});
   }
  }
  const visit=(node:import("typescript").Node):void=>{
   if(ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword&&node.arguments.length===1&&ts.isStringLiteral(node.arguments[0]!)){
    const path=node.arguments[0]!.text;if(path.startsWith("./")||path.startsWith("../"))dynamicImports.push({path,static:false});
   }
   ts.forEachChild(node,visit);
  };
  visit(source);
  expect([...staticImports,...dynamicImports],row.name).toEqual(row.expected);
 }
});
