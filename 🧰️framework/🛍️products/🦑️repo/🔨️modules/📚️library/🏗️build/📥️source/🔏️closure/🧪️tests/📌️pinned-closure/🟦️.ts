import{capturedLoaderPrefixV1}from"../../🍞️bun/🚚️launch/🟨️.mjs";
/** 📌️ Contract: the real closure loader runs the real Source revision reader and its whole dependency closure in a pinned child; after the live copy of every admitted file is overwritten, every captured path (the reader module itself included) is still read with its admitted digest, under the current loader and under a sealed loader generation that predates the pinned reader. Checked against Python's hashlib. */
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{closeSync,mkdirSync,mkdtempSync,openSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{spawnSync}from"node:child_process";
import{tmpdir}from"node:os";
import{dirname,extname,isAbsolute,join,relative,resolve,sep}from"node:path";
import{fileURLToPath}from"node:url";
import{isBuiltin}from"node:module";
import{buildSourceClosureStreamLoaderV1}from"../../🟦️.ts";
import fixture from"./🔣️.json";
import{contentsVariableV1}from"../🗃️contents/🟦️.ts";
import{ContentStoreV1,manifestTextV1}from"../../../../🏛️sealed/🌳️state/🟦️.ts";

const framework=fileURLToPath(new URL("../../../../../../../../../",import.meta.url)),reader=fileURLToPath(new URL("../../../../📥️inputs/🔏️revision/🟨️.mjs",import.meta.url));
const sha=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");

function closureOf(entry:string):Map<string,{bytes:Buffer;imports:Record<string,string>}>{
 const seen=new Map<string,{bytes:Buffer;imports:Record<string,string>}>(),pending=[entry];
 while(pending.length){
  const path=resolve(pending.pop()!);if(seen.has(path))continue;
  const name=relative(framework,path);if(isAbsolute(name)||name.startsWith(".."+sep))throw Error("Closure leaves the framework: "+path);
  const bytes=readFileSync(path),imports:Record<string,string>={};
  if(extname(path)!==".json")for(const row of new Bun.Transpiler({loader:/\.[cm]?tsx?$/u.test(path)?"ts":"js"}).scanImports(bytes.toString("utf8"))){
   if(isBuiltin(row.path)||row.path==="bun"||row.path.startsWith("bun:"))continue;
   if(!row.path.startsWith("."))throw Error("Explicit closure dependency required: "+row.path);
   const target=resolve(dirname(path),row.path);imports[row.path]=relative(framework,target).split(sep).join("/");pending.push(target);
  }
  seen.set(path,{bytes,imports});
 }
 return seen;
}

function runPinned(loader:string):{status:number|null;out:string;err:string;admitted:Record<string,string>;root:string}{
 const area=realpathSync(mkdtempSync(join(tmpdir(),"pc-"))),root=join(area,"t"),files=closureOf(reader);
 try{
  const rows=new Map<string,{bytes:Buffer;imports:Record<string,string>}>();
  for(const[path,row]of files){const name=relative(framework,path).split(sep).join("/");rows.set(name,row);mkdirSync(dirname(join(root,name)),{recursive:true});writeFileSync(join(root,name),row.bytes);}
  const own=relative(framework,reader).split(sep).join("/"),entry=`import{withImplementationPinV1,captureBoundedSourceRevisionV1}from"./${own}";import{writeFileSync}from"node:fs";import{join}from"node:path";
export async function runCapturedBuildSourceV1(){const physical=(globalThis as any).__semioCapturedSelectionV1.physical,root=physical.root,answers:Record<string,string>={},errors:Record<string,string>={};
for(const row of physical.sources)writeFileSync(join(root,row.path),${JSON.stringify(fixture.overwrite)});
await withImplementationPinV1(async()=>{for(const row of physical.sources){try{answers[row.path]=captureBoundedSourceRevisionV1(join(root,row.path),8388608,false).sha256;}catch(error){errors[row.path]=String((error as Error).message).slice(0,200);}}});
console.log(JSON.stringify({answers,errors}));}`;
  rows.set("entry.ts",{bytes:Buffer.from(entry),imports:{["./"+own]:own}});writeFileSync(join(root,"entry.ts"),entry);
  const sorted=[...rows].sort(([a],[b])=>Buffer.compare(Buffer.from(a),Buffer.from(b))),admitted=Object.fromEntries(sorted.map(([name,row])=>[name,sha(row.bytes)]));
  const store=new ContentStoreV1(area),text=manifestTextV1({version:1,root,entry:"entry.ts",files:sorted.map(([name,row])=>{store.put(sha(row.bytes),row.bytes);return{path:name,sha256:sha(row.bytes),size:row.bytes.length,imports:row.imports};})}),file=join(area,"snapshot.json");
  writeFileSync(file,text);const descriptor=openSync(file,"r");
  try{const run=spawnSync(process.execPath,[...capturedLoaderPrefixV1(loader),sha(text)],{encoding:"utf8",env:{...process.env,[contentsVariableV1]:area,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"},stdio:["ignore","pipe","pipe",descriptor]});return{status:run.status,out:run.stdout,err:run.stderr,admitted,root};}finally{closeSync(descriptor);}
 }finally{rmSync(area,{recursive:true,force:true});}
}

const generations:Record<string,string>={current:buildSourceClosureStreamLoaderV1,sealed:buildSourceClosureStreamLoaderV1.replace("'import.meta.semioCapturedPhysicalSourceReader':'globalThis.__semioCapturedReaderV1',","")};

test("the sealed loader generation really lacks the pinned reader",()=>{expect(generations.sealed).not.toContain("semioCapturedPhysicalSourceReader");expect(generations.current).toContain("semioCapturedPhysicalSourceReader");});

for(const generation of fixture.loaders)test("a pinned child reads every captured path with its admitted digest after the live files were overwritten: "+generation,()=>{
 const run=runPinned(generations[generation]!);
 expect(run.err).toBe("");expect(run.status).toBe(0);
 const result=JSON.parse(run.out.trim().split("\n").at(-1)!) as{answers:Record<string,string>;errors:Record<string,string>};
 expect(result.errors).toEqual({});
 expect(Object.keys(result.answers).sort()).toEqual(Object.keys(run.admitted).sort());
 expect(Object.keys(result.answers)).toContain(relative(framework,reader).split(sep).join("/"));
 expect(result.answers).toEqual(run.admitted);
 const python=Bun.spawnSync(["python3","-I","-c","import hashlib,sys;print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())"],{stdin:readFileSync(reader)});expect(python.stdout.toString().trim()).toBe(result.answers[relative(framework,reader).split(sep).join("/")]);
},120000);
