import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./lineage.json" with {type:"json"};

test("font artifact lends the products phase and actual reader control",async()=>{
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("font.ts",text,ts.ScriptTarget.Latest,true),fn=tree.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="withRetainedFontArtifactV1");if(!fn)throw Error("Actual retained font artifact owner required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText.replaceAll("export ",""),db=new Database(":memory:"),parent={id:"parent"},storePhase={id:"store"},readerPhase={id:"artifact",signal:new AbortController().signal},store={root:"/store",storage:{},control:parent},artifact={control:readerPhase,files:["font"],path:"/artifact",recheck:async()=>{}},bytes=new Uint8Array([1]);
 db.run("create table phase (id text, parent text)");db.run("insert into phase values ('parent',null),('store','parent'),('artifact','store')");
 const ports={readNativeCallerAuthorityV1:()=>({repositoryRoot:"/workspace"}),requireRetainedFontPreparationV1:()=>({sourceDigest:"digest"}),publishFontArtifactV1:async()=>{},withRepositoryCacheStoreV1:async(_:unknown,__:unknown,___:unknown,____:unknown,body:Function)=>body(store,storePhase),withRepositoryArtifactV1:async(options:any,body:Function)=>{expect(options.phaseControl).toBe(storePhase);return body({});},withRepositoryArtifactTaskV1:async(_:unknown,__:unknown,body:Function)=>body(artifact),fontAssetRootV1:()=>"/font",protocol:{owner:"owner",maximumAssetBytes:10,maximumManifestBytes:10,maximumFiles:1},FONT_ASSET:"font",readFile:async()=>bytes,join:(...x:string[])=>x.join("/"),validateFontAsset:()=>{}};
 try{const run=new Function(...Object.keys(ports),code+";return withRetainedFontArtifactV1;")(...Object.values(ports));await run({}, {capabilities:{}},parent,async(_:unknown,control:typeof readerPhase)=>{expect(control).toBe(readerPhase);const rows=db.query("with recursive lineage(id,parent) as (select id,parent from phase where id=? union all select p.id,p.parent from phase p join lineage l on p.id=l.parent) select id from lineage").values(control.id).map(x=>x[0]);expect(rows).toEqual([...fixture.phases].reverse());});}finally{db.close();}
});
