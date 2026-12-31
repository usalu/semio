import{capturedLoaderArgumentsV1,capturedLoaderPrefixV1}from"../../🍞️bun/🚚️launch/🟨️.mjs";
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawn}from"node:child_process";
import{createHash}from"node:crypto";
import{createRequire}from"node:module";
import{mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join,relative,sep}from"node:path";
import{buildSourceClosureIdentityV1,buildSourceClosureStreamLoaderV1}from"../../🟦️.ts";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1,nxAuthorizerCapturedImportsV1}from"../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import{closureRefusalCatalogPathV1,closureRefusalMessagesV1}from"../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
import sitesCatalog from"../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🧬️schema/🔣️.json";
import{buildSourceClosureNodeArgumentsV1}from"../../🟢️node/🟨️.mjs";
import policyContract from"../../🧬️schema/🔣️.json";
import fixture from"./🔣️.json";
import mountFixture from"./📦️mount.json";
import{contentsVariableV1}from"../🗃️contents/🟦️.ts";
import{ContentStoreV1,manifestTextV1}from"../../../../🏛️sealed/🌳️state/🟦️.ts";

type Outcome={status:"ok";value:unknown}|{status:"refused";message:string};
const fixtureSchema={type:"object",additionalProperties:false,required:["version","entry","roots","files","late","cases","drift"],properties:{version:{const:1},entry:{type:"string"},roots:{type:"object",additionalProperties:{type:"array",items:{type:"string"}}},files:{type:"object",additionalProperties:{type:"string"}},late:{type:"object",additionalProperties:{type:"string"}},drift:{type:"object",additionalProperties:false,required:["file","text","code"],properties:{file:{type:"string"},text:{type:"string"},code:{enum:Object.keys(closureRefusalMessagesV1)}}},cases:{type:"array",minItems:1,items:{type:"object",additionalProperties:false,required:["name","expression","outcome"],properties:{name:{type:"string",minLength:1},expression:{type:"string",minLength:1},outcome:{enum:["ok","refused"]},value:{},code:{enum:Object.keys(closureRefusalMessagesV1)}}}}}};
const prefix=(code:string,language:"en"|"de")=>(closureRefusalMessagesV1 as Record<string,Record<string,{refusal:string}>>)[code]![language]!.refusal.split("{")[0]!;

/** 🪢️ A source snapshot explicitly attaches independently stored packages. The native resolver witnesses both the selected export and lookup through unbound ancestors. */
test("captures explicitly attached packages by version and refuses unattached ancestor packages",async()=>{
 const area=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"cm-"));
 const signal=new AbortController().signal,name=mountFixture.package,packageRoot=join(area,"node_modules",name),entry="main.ts";
 const manifest=(version:string)=>writeFileSync(join(packageRoot,"package.json"),JSON.stringify({name,version,main:mountFixture.entry}));
 try{
  mkdirSync(packageRoot,{recursive:true});
  writeFileSync(join(packageRoot,mountFixture.entry),`module.exports=${JSON.stringify(mountFixture.value)}`);
  for(const row of mountFixture.cases){
   manifest(mountFixture.version);
   const root=join(area,row.scope),source=join(root,entry),memo=join(area,row.scope+".memo.json"),served:string[]=[];
   mkdirSync(join(root,"node_modules"),{recursive:true});
   writeFileSync(join(root,"package.json"),JSON.stringify({private:true,dependencies:{[name]:mountFixture.version}}));
   writeFileSync(source,`import value from ${JSON.stringify(name)}; export default value;`);
   if(row.mount)symlinkSync(packageRoot,join(root,"node_modules",name),"junction");
   const native=createRequire(source);
   expect(realpathSync(native.resolve(name))).toBe(join(packageRoot,mountFixture.entry));
   expect(native(name)).toBe(mountFixture.value);
   const capture=()=>captureNxAuthorizerSourcesV1(root,entry,signal,{installed:true,memo:{file:memo,served:mode=>served.push(mode)}});
   if(!row.accepted){const attempted=relative(root,join(packageRoot,mountFixture.entry)).split(sep).join("/");await expect(capture()).rejects.toThrow("Closed authorizer relative source path required: "+JSON.stringify(attempted));continue;}
   for(const version of [mountFixture.version,mountFixture.version,mountFixture.changedVersion]){
    manifest(version);
    const captured=await capture();
    expect(nxAuthorizerCapturedImportsV1(root,captured).get(entry)?.[name]).toBe(`installed:${name}@${version}`);
    expect(captured.manifest.sources.map(item=>item.path)).toEqual([entry,"package.json"]);
   }
   expect(served).toEqual(["capture","memo","capture"]);
  }
 }finally{rmSync(area,{recursive:true,force:true});}
});

/** ▶️ Runs the captured entry of the fixture workspace through the real stream loader. */
let contents="";
async function runLoaderV1(workspace:string,text:string,sha:string,language:string):Promise<Record<string,Outcome>|string>{
 const hook="build.onResolve({filter:/.*/},item=>{if(item.path.startsWith('semio-capture/')",trace="build.onResolve({filter:/.*/},item=>{console.error('OBS',JSON.stringify(item));if(item.path.startsWith('semio-capture/')";
 const selected=process.env.SEMIO_CAPTURED_ROUTE_DEBUG==="1"?buildSourceClosureStreamLoaderV1.replace(hook,trace):buildSourceClosureStreamLoaderV1;
 const child=spawn(process.execPath,capturedLoaderArgumentsV1(selected,[sha]),{cwd:workspace,stdio:["ignore","pipe","pipe","pipe"],env:{...process.env,[contentsVariableV1]:contents,SEMIO_LANGUAGE:language}});let out="",err="";child.stdout!.on("data",data=>out+=data);child.stderr!.on("data",data=>err+=data);(child.stdio[3] as NodeJS.WritableStream).end(text);
 await new Promise(resolve=>child.on("close",resolve));if(process.env.SEMIO_CAPTURED_ROUTE_DEBUG==="1")console.error(err);const line=out.split("\n").find(row=>row.startsWith("RESULT "));return line?JSON.parse(line.slice(7)):err;
}

/** 🧪️ Every derived site class resolves, and every undeclared one is refused with a named English and German text. */
test("the real loader serves derived packages and roots and refuses everything else with named texts",async()=>{
 expect(new Ajv({strict:false,allowUnionTypes:true}).validate(fixtureSchema,fixture)).toBe(true);
 const area=mkdtempSync(join(realpathSync(tmpdir()),"cs-")),put=(path:string,text:string)=>{mkdirSync(dirname(join(area,path)),{recursive:true});writeFileSync(join(area,path),text);};
 try{
  for(const[path,text]of Object.entries(fixture.files))put(path,text);
  const entry=`import{createRequire}from"node:module";import{readFileSync}from"node:fs";import{join}from"node:path";import helper from"./helper.ts";import fakeStatic from"fake-pkg";
export async function runCapturedBuildSourceV1(){const out:Record<string,unknown>={},req=createRequire(import.meta.url),root=import.meta.dir;void join;void readFileSync;
 const t=async(name:string,f:()=>unknown)=>{try{out[name]={status:"ok",value:await f()};}catch(error){out[name]={status:"refused",message:String((error as Error).message)};}};
${fixture.cases.map(row=>` await t(${JSON.stringify(row.name)},async()=>(${row.expression}));`).join("\n")}
 console.log("RESULT "+JSON.stringify(out));}`;
  put(fixture.entry,entry);
  const source=await captureNxAuthorizerSourcesV1(area,fixture.entry,new AbortController().signal,{installed:true,roots:new Map(Object.entries(fixture.roots))}),bytes=new Map(nxAuthorizerCapturedBytesV1(source)),imports=new Map(nxAuthorizerCapturedImportsV1(area,source));bytes.set(closureRefusalCatalogPathV1,Buffer.from(JSON.stringify(sitesCatalog)));imports.set(closureRefusalCatalogPathV1,{});
  const store=new ContentStoreV1(area),files=[...bytes].sort(([a],[b])=>Buffer.compare(Buffer.from(a),Buffer.from(b))).map(([path,value])=>{const sha256=createHash("sha256").update(value).digest("hex");store.put(sha256,Buffer.from(value));return{path,sha256,size:value.byteLength,imports:imports.get(path)!};}),snapshot={version:1 as const,root:area,entry:fixture.entry,files},text=manifestTextV1(snapshot),sha=buildSourceClosureIdentityV1(snapshot),bare={...snapshot,files:files.filter(file=>file.path!==closureRefusalCatalogPathV1)},bareText=manifestTextV1(bare),bareSha=buildSourceClosureIdentityV1(bare);contents=area;
  expect(imports.get(fixture.entry)!["fake-pkg"]).toBe("installed:fake-pkg@1.2.3");expect(imports.get(fixture.entry)!["@scoped/lib/main.js"]).toBe("installed:@scoped/lib@0.0.1");expect(imports.get(fixture.entry)!["semio-root:computed/a.mjs"]).toBe("computed/a.mjs");expect(files.map(file=>file.path)).not.toContain("computed/b.mjs");
  for(const[path,value]of Object.entries(fixture.late))put(path,value);
  const native=createRequire(join(area,fixture.entry));expect(native("fake-pkg").value).toBe("fake-1.2.3");
  const runtime=join(area,"runtime");
  put("runtime/node_modules/fake-pkg/package.json", JSON.stringify({name:"fake-pkg",version:"9.9.9",main:"index.js"}));
  put("runtime/node_modules/fake-pkg/index.js",'module.exports={value:"foreign-9.9.9"};');
  expect(createRequire(join(runtime,"entry.ts"))("fake-pkg").value).toBe("foreign-9.9.9");
  for(const language of["en","de"]as const){
   const result=await runLoaderV1(runtime,text,sha,language);expect(typeof result,String(result)).toBe("object");
   for(const row of fixture.cases){const actual=(result as Record<string,Outcome>)[row.name]!;expect(actual,row.name).toBeDefined();
    if(row.outcome==="ok"){expect(actual,row.name).toEqual({status:"ok",value:row.value});}
    else{expect(actual.status,row.name).toBe("refused");const message=(actual as{message:string}).message;expect(message,row.name).toContain(prefix(row.code!,language));expect(message,row.name).not.toContain(prefix(row.code!,language==="en"?"de":"en"));expect(message,row.name).toContain("Fix:".replace("Fix:",language==="en"?"Fix:":"Behebung:"));}}
  }
  const bareResult=await runLoaderV1(area,bareText,bareSha,"en");expect(typeof bareResult,String(bareResult)).toBe("object");
  for(const row of fixture.cases)if(row.outcome==="refused"){const message=((bareResult as Record<string,Outcome>)[row.name] as{message:string}).message;expect(message,row.name).toStartWith(row.code+": {");expect(message,row.name).not.toContain("Fix:");}
  put(fixture.drift.file,fixture.drift.text);
  const drifted=await runLoaderV1(area,text,sha,"en");expect(typeof drifted).toBe("string");expect(drifted as string).toContain(prefix(fixture.drift.code,"en"));expect(drifted as string).toContain("fake-pkg@1.2.3 -> 9.9.9");expect(drifted as string).toContain(join(area,"node_modules","fake-pkg"));
  const driftedDe=await runLoaderV1(area,text,sha,"de");expect(typeof driftedDe).toBe("string");expect(driftedDe as string).toContain(prefix(fixture.drift.code,"de"));expect(driftedDe as string).toContain(join(area,"node_modules","fake-pkg"));
  const linked=join(area,"linked");
  put("linked/package.json",'{"name":"workspace","version":"1.0.0"}');
  put("elsewhere/fake-pkg/package.json",JSON.stringify({name:"fake-pkg",version:"1.2.3",main:"index.js"}));
  put("elsewhere/fake-pkg/index.js",'module.exports={value:"foreign-1.2.3"};');
  mkdirSync(linked,{recursive:true});rmSync(join(area,"node_modules","fake-pkg"),{recursive:true,force:true});symlinkSync(join(area,"elsewhere","fake-pkg"),join(area,"node_modules","fake-pkg"),"dir");
  const throughLink=await runLoaderV1(linked,text,sha,"en");expect(typeof throughLink,String(throughLink)).toBe("object");
  put("elsewhere/fake-pkg/package.json",JSON.stringify({name:"fake-pkg",version:"8.8.8",main:"index.js"}));
  const linkedDrift=await runLoaderV1(linked,text,sha,"en");expect(typeof linkedDrift).toBe("string");expect(linkedDrift as string).toContain("fake-pkg@1.2.3 -> 8.8.8");expect(linkedDrift as string).not.toContain("-> 1.0.0");expect(linkedDrift as string).toContain(join(area,"elsewhere","fake-pkg"));
 }finally{rmSync(area,{recursive:true,force:true});}
},120000);


/** 🧭️ The builder's actual require expression is authorized by its declaring module and resolves the captured checkout package. */
test("tool-check TypeScript require uses its captured declaring module",async()=>{
 const area=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"ci-")),put=(path:string,text:string)=>{mkdirSync(dirname(join(area,path)),{recursive:true});writeFileSync(join(area,path),text);};
 try{
  const builder=readFileSync(new URL("../../../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🔌️builder/🟦️.ts",import.meta.url),"utf8"),expression=builder.match(/memberFactsV1\((createRequire.+?) as typeof import\("typescript"\)/u)?.[1];
  expect(expression).toBeDefined();
  put("package.json",JSON.stringify({private:true,dependencies:{typescript:"1.2.3"}}));
  put("node_modules/typescript/package.json",JSON.stringify({name:"typescript",version:"1.2.3",main:"index.js"}));
  put("node_modules/typescript/index.js",'module.exports={value:"checkout"}');
  put("src/owner.ts",`import{createRequire}from"node:module";import{join,dirname}from"node:path";const root=dirname(import.meta.dir);export async function runCapturedBuildSourceV1(){let previous;try{previous=createRequire(join(root,"package.json"))("typescript").value;}catch(error){previous=String(error.message);}console.log("RESULT "+JSON.stringify({previous,typescript:{status:"ok",value:${expression}.value}}));}`);
  expect(createRequire(join(area,"package.json"))("typescript").value).toBe("checkout");
  expect(createRequire(join(area,"src/owner.ts"))("typescript").value).toBe("checkout");
  const source=await captureNxAuthorizerSourcesV1(area,"src/owner.ts",new AbortController().signal,{installed:true}),bytes=new Map(nxAuthorizerCapturedBytesV1(source)),imports=new Map(nxAuthorizerCapturedImportsV1(area,source));
  expect(imports.get("src/owner.ts")?.typescript).toBe("installed:typescript@1.2.3");
  expect(imports.get("package.json")?.typescript).toBeUndefined();
  bytes.set(closureRefusalCatalogPathV1,Buffer.from(JSON.stringify(sitesCatalog)));imports.set(closureRefusalCatalogPathV1,{});
  const store=new ContentStoreV1(area),files=[...bytes].sort(([a],[b])=>Buffer.compare(Buffer.from(a),Buffer.from(b))).map(([path,value])=>{const sha256=createHash("sha256").update(value).digest("hex");store.put(sha256,Buffer.from(value));return{path,sha256,size:value.byteLength,imports:imports.get(path)!};}),snapshot={version:1 as const,root:area,entry:"src/owner.ts",files};contents=area;
  put("runtime/node_modules/typescript/package.json",JSON.stringify({name:"typescript",version:"9.9.9",main:"index.js"}));
  put("runtime/node_modules/typescript/index.js",'module.exports={value:"runtime"}');
  expect(createRequire(join(area,"runtime/entry.ts"))("typescript").value).toBe("runtime");
  const result=await runLoaderV1(join(area,"runtime"),manifestTextV1(snapshot),buildSourceClosureIdentityV1(snapshot),"en");
  expect(typeof result).toBe("object");
  const actual=result as Record<string,unknown>;expect(actual.previous).toContain('"kind":"require","importer":"package.json","specifier":"typescript","declaringImage":true,"declared":false,"targetImage":false');expect(actual.typescript).toEqual({status:"ok",value:"checkout"});
 }finally{rmSync(area,{recursive:true,force:true});}
},60000);

/** 📦️ The pinned system Node loader accepts the same derived installed-package targets and loads them natively. */
test("the Node loader serves installed package targets",async()=>{
 const node=Bun.which("node");if(!node)return;
 const area=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"cn-")),put=(path:string,text:string)=>{mkdirSync(dirname(join(area,path)),{recursive:true});writeFileSync(join(area,path),text);};
 try{
  for(const[path,text]of Object.entries(fixture.files))put(path,text);
  put("node-entry.mjs",`import fake from"fake-pkg";import{createRequire}from"node:module";export async function runCapturedBuildSourceV1(){console.log("NODE "+JSON.stringify({fake:fake.value}));}`);
  const source=await captureNxAuthorizerSourcesV1(area,"node-entry.mjs",new AbortController().signal,{installed:true}),bytes=nxAuthorizerCapturedBytesV1(source),imports=nxAuthorizerCapturedImportsV1(area,source);
  const store=new ContentStoreV1(area),files=[...bytes].sort(([a],[b])=>Buffer.compare(Buffer.from(a),Buffer.from(b))).map(([path,value])=>{const sha256=createHash("sha256").update(value).digest("hex");store.put(sha256,Buffer.from(value));return{path,sha256,size:value.byteLength,imports:imports.get(path)!};}),snapshot={version:1 as const,root:area,entry:"node-entry.mjs",files},policy=policyContract.definitions.Policy.const,launch=buildSourceClosureNodeArgumentsV1(snapshot,policy,512,node);
  const child=spawn(node,[...launch.argv],{cwd:area,env:{...process.env,[contentsVariableV1]:area},stdio:["pipe","pipe","pipe"]});let out="",err="";child.stdout.on("data",data=>out+=data);child.stderr.on("data",data=>err+=data);child.stdin.end(launch.bootstrap);await new Promise(resolve=>child.on("close",resolve));
  expect(out.split("\n").find(line=>line.startsWith("NODE ")),err).toBe('NODE {"fake":"fake-1.2.3"}');
 }finally{rmSync(area,{recursive:true,force:true});}
},60000);

/** 🪪️ A loader started without the digest of its snapshot refuses before anything is authenticated, by the machine token of the refusal and no catalog text. */
test("the real loader names a refusal raised before authentication by its code",async()=>{
 const child=spawn(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1)],{stdio:["ignore","pipe","pipe","pipe"]});let err="";child.stderr!.on("data",data=>err+=data);(child.stdio[3] as NodeJS.WritableStream).end("");
 await new Promise(resolve=>child.on("close",resolve));expect(err).toContain("digest-required: {}");expect(err).not.toContain("Fix:");
},60000);

/** 🧩️ The sealed loader owns every resolution of the implementation it runs; modules of a plan's capture namespace are plan data (pinned by the plan's revision), so it hands their resolution and loading to the hooks of the plan loader and refuses nothing about them. */
test("the sealed loader delegates the plan capture namespace to the plan loader instead of refusing it as an uncaptured implementation import",()=>{
 const resolve=buildSourceClosureStreamLoaderV1.indexOf("build.onResolve({filter:/.*/},item=>{if(item.path.startsWith('semio-capture/')||item.importer?.startsWith('semio-capture:'))return globalThis.__semioPlanResolveV1?.(item);");
 expect(resolve,"the plan namespace is handled before any implementation image check").toBeGreaterThan(-1);
 expect(buildSourceClosureStreamLoaderV1.indexOf("build.onLoad({filter:/.*/,namespace:'semio-capture'},item=>globalThis.__semioPlanLoadV1(item))")).toBeGreaterThan(resolve);
 expect(buildSourceClosureStreamLoaderV1.indexOf("sourceImportRefusal('import'",resolve)).toBeGreaterThan(resolve);
});
