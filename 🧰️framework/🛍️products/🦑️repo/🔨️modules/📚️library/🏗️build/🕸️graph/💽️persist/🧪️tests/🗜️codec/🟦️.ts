import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,mkdirSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import ts from "typescript";
import schema from "../../🧬️schema/🔣️.json";
import {gunzipSync} from "fflate";
import fixture from "./🔣️.json";
import * as persist from "../../🟨️.mjs";

const roots:string[]=[],lab=()=>{const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"persist-codec-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const sha=(body:string)=>createHash("sha256").update(body).digest("hex");

test("owner and fleet APIs preserve canonical bytes in a separate compressed namespace",async()=>{
 const root=lab(),input={...fixture.input,half:"inputs" as const,root},old=join(root,"graph-persist");mkdirSync(old);const legacy=join(old,persist.halfKeyV1("o","q")+".json");writeFileSync(legacy,"old");
 expect(await persist.adoptHalfV1({...input,holds:()=>true})).toMatchObject({kind:"miss",reason:"absent"});
 const hash=persist.storeHalfV1(input),directory=join(root,"graph-persist-v2"),names=readdirSync(directory);expect(names).toHaveLength(1);
 const packed=readFileSync(join(directory,names[0]!)),end=packed.indexOf(10),header=JSON.parse(packed.subarray(0,end).toString()),body=Buffer.from(gunzipSync(packed.subarray(end+1))).toString();
 expect(body).toBe(fixture.canonicalBody);expect(hash).toBe(sha(body));expect(header.plainHash).toBe(hash);expect(readFileSync(legacy,"utf8")).toBe("old");
 expect(persist.readHalfBodyV1(root,"o","q")).toBe(body);
 expect(await persist.adoptHalfV1({...input,holds:()=>true})).toMatchObject({kind:"hit",recordSha:hash,facts:input.facts});
 expect(persist.listHalvesV1(root,"f","r")).toEqual([{owner:"o",question:"q",recordSha:hash,body}]);
 const other=lab();expect(persist.installHalfBodyV1(other,{owner:"o",question:"q",recordSha:hash},body)).toBe(true);expect(persist.readHalfBodyV1(other,"o","q")).toBe(body);
});

test("corrupt or oversized envelopes are misses across all readers",async()=>{
 const root=lab(),input={...fixture.input,half:"inputs" as const,root};persist.storeHalfV1(input);
 const directory=join(root,"graph-persist-v2"),file=join(directory,readdirSync(directory)[0]!),packed=readFileSync(file),end=packed.indexOf(10),header=JSON.parse(packed.subarray(0,end).toString()),payload=packed.subarray(end+1);
 for(const damaged of [{...header,plainBytes:134217729},{...header,plainBytes:1},{...header,plainHash:"0".repeat(64)}]){
  writeFileSync(file,Buffer.concat([Buffer.from(JSON.stringify(damaged)+"\n"),payload]));
  expect(persist.readHalfBodyV1(root,"o","q")).toBeUndefined();expect(persist.listHalvesV1(root,"f","r")).toEqual([]);expect(await persist.adoptHalfV1({...input,holds:()=>true})).toMatchObject({kind:"miss",reason:"corrupt"});
 }
 const bad=Buffer.from(packed);bad[bad.length-1]^=1;writeFileSync(file,bad);expect(persist.readHalfBodyV1(root,"o","q")).toBeUndefined();
});

test("atomic replacement never exposes a partial compressed record",async()=>{
 const root=lab(),base={root,format:"f",registryDigest:"r",owner:"o",half:"inputs" as const,question:"q",facts:{revision:0,text:"owner".repeat(8000)},rows:[]};
 persist.storeHalfV1(base);
 const worker=new Worker(new URL("./👷️worker.ts",import.meta.url).href);let done=false;worker.onmessage=()=>{done=true;};worker.postMessage(root);
 try{
  for(let attempts=0;!done&&attempts<10000;attempts++){
   const body=persist.readHalfBodyV1(root,"o","q");expect(body).toBeDefined();const value=JSON.parse(body!);expect(value.facts.text).toBe(base.facts.text);expect(value.facts.revision).toBeGreaterThanOrEqual(0);
   await Bun.sleep(1);
  }
  expect(done).toBe(true);expect(JSON.parse(persist.readHalfBodyV1(root,"o","q")!).facts.revision).toBe(100);
 }finally{worker.terminate();}
});

test("oversized optional persistence is refused without failing graph work",()=>{
 const policy=schema.definitions.CodecPolicy.const,original=policy.maximumPlainBytes;expect(original).toBeGreaterThan(83*1024*1024);
 const source=readFileSync(new URL("../../../📥️load/🟦️.ts",import.meta.url),"utf8"),ast=ts.createSourceFile("load.ts",source,ts.ScriptTarget.Latest,true);let callback:ts.ArrowFunction|undefined;
 const visit=(node:ts.Node)=>{if(ts.isPropertyAssignment(node)&&node.name.getText(ast)==="persist"&&ts.isArrowFunction(node.initializer)&&node.initializer.getText(ast).includes("checkpoint?.save"))callback=node.initializer;ts.forEachChild(node,visit);};visit(ast);if(!callback)throw Error("graph persistence callback required");
 const code=ts.transpileModule("const callback="+callback.getText(ast)+";",{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 let saved=0,progress=0;const root=lab(),checkpoint={save:()=>{saved++;},stats:()=>undefined},producer={storeHalfV1:persist.storeHalfV1};
 const ports={checkpoint,scope:"scope",producer,join,dirname,path:join(root,"selected","entry"),loadedGraphAdmissionFormatV1:"f",registryDigest:"r",owner:{name:"o"},question:{half:"inputs"},suffix:"q",progressPartialMemoV1:()=>{progress++;},report:{count:()=>{}},troubleSeen:""};
 const run=Function(...Object.keys(ports),code+";return callback")(...Object.values(ports));
 try{policy.maximumPlainBytes=1024;expect(()=>run({facts:{value:"x".repeat(2048)},rows:[]})).not.toThrow();expect({saved,progress}).toEqual({saved:1,progress:1});expect(persist.installHalfBodyV1(root,{owner:"o",question:"q",recordSha:"0".repeat(64)},"x".repeat(2048))).toBe(false);}finally{policy.maximumPlainBytes=original;}
});
