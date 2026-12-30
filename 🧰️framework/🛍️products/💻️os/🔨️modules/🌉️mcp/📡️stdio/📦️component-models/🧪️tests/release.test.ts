import {Database} from "bun:sqlite";
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,join,resolve} from "node:path";
import ts from "typescript";
import {acquireResourceLease} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {createMcpModelCopyStoreV1} from "../🔗️copies/🟦️.ts";
import rows from "./🔣️release.json" with {type:"json"};

const made:string[]=[];
afterAll(()=>{for(const path of made)rmSync(path,{recursive:true,force:true});});

for(const row of rows)test("component admission and the product image: "+row.name,async()=>{
 const base=mkdtempSync(join(tmpdir(),"semio-release-"));made.push(base);
 const products=join(base,"products"),generation="a".repeat(24),source=join(products,"browser","prototype","component-models","f".repeat(24),generation),files=["📦️component.wasm"];
 mkdirSync(source,{recursive:true});writeFileSync(join(source,files[0]!),"component");
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}};
 const image=(mode:"shared"|"exclusive")=>acquireResourceLease({directory:join(base,"leases"),resource:"image:products",mode,signal:control.signal,timeoutMs:0});
 const copies=createMcpModelCopyStoreV1(join(base,"shared"),{lease:acquireResourceLease,space:()=>({free:row.free,capacity:2**40}),report:()=>{}});
 let retained=0;
 const tree=ts.createSourceFile("models.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const declaration=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withMcpComponentEnvironmentV1")!;
 const code=ts.transpileModule(declaration.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const ports={
  requireIssuedResourceControlInvocationV1:()=>{},policy:{environment:"MODELS"},readNativeCallerAuthorityV1:()=>({sourceRoot:"/live",original:{buildMode:"prototype"}}),sameCallerCheckoutV1:()=>true,
  resolve,join,readFile:async()=>"{}",readNativeCatalogV1:()=>({plugins:row.models?[{pluginId:"writer",cratePath:"plugins/writer/rust"}]:[]}),
  lstat:async()=>({isDirectory:()=>true}),repositoryCachePartitionDirectoryV1:()=>products,
  withRepositoryCacheStoreV1:async(_w:unknown,_n:unknown,_i:unknown,_p:unknown,body:(store:unknown,control:unknown)=>Promise<unknown>)=>{const lease=await image("shared");try{return await body({root:products,storage:{},control},control);}finally{lease.release();}},
  readComponentModelIntentV1:(value:unknown)=>value,componentModelLayoutV1:()=>({head:join(products,"head.json")}),resolveComponentModelRequestV1:async()=>({path:source}),
  withRepositoryArtifactGroupV1:async(_r:unknown,body:(value:unknown)=>Promise<unknown>)=>{retained++;try{return await body({});}finally{retained--;}},
  withRepositoryArtifactGroupTaskV1:async(_g:unknown,_i:unknown,body:(value:unknown)=>Promise<unknown>)=>body({artifacts:[{path:source,files}],control}),
  readRetainedComponentModelV1:async()=>({root:source,recheck:async()=>{}}),mcpModelCopyStoreV1:()=>copies,
  encodeMcpComponentModelManifestV1:JSON.stringify,process:{stderr:{write:()=>{}}},
 };
 const run=new Function(...Object.keys(ports),code+";return withMcpComponentEnvironmentV1;")(...Object.values(ports));
 let root="";
 const answer=await run("/live",{},control,{SEMIO_PLUGIN_CATALOG:"/catalog"},async(env:Record<string,string>)=>{
  expect(retained).toBe(row.retained);
  root=row.models?JSON.parse(env.MODELS!).models[0].root:"";
  expect(root===""?"none":root===source?"image":"copy").toBe(row.serves);
  const maintenance=await image("exclusive").catch(()=>undefined);
  expect(maintenance!==undefined).toBe(row.free_image);
  if(maintenance){
   renameSync(products,products+"-detached");
   if(root){expect(basename(root)).toBe(generation);expect(readFileSync(join(root,files[0]!),"utf8")).toBe("component");}
   renameSync(products+"-detached",products);
   maintenance.release();
  }
  return "served";
 });
 expect(answer).toBe("served");
 if(row.serves==="copy")expect(()=>readdirSync(root)).toThrow();
 const db=new Database(":memory:");
 try{expect(db.query<{free:number},[number,number]>("select (?1=0 or ?2>0) free").get(Number(row.models),row.free)!.free).toBe(Number(row.free_image));}finally{db.close();}
});
