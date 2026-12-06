import {test,expect} from "bun:test";
import * as bundle from "../🟦️.ts";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,isAbsolute,sep} from "node:path";
import ts from "typescript";
import fixture from "./retained-module.json" with {type:"json"};
import identitySchema from "../🧬️schema/🔣️.json" with {type:"json"};

test("retained module requires an issued Host",()=>{
 const run=(bundle as any).withRetainedHubPluginModuleAssetsV1;expect(typeof run).toBe("function");expect(()=>run({}, {}, async()=>{})).toThrow("Actual live local Hub Host required");
});

test("retained module keeps authentic assets borrowed through consumption",async()=>{
 expect(new Ajv().validate({type:"object",required:["version","cases","ordinary"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",minItems:7},ordinary:{type:"array",minItems:3}}},fixture)).toBe(true);
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("module.ts",text,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRetainedHubPluginModuleAssetsV1");if(!fn)throw Error("Actual module helper required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),db=new Database(":memory:");
 try{for(const row of fixture.cases){const events:string[]=[],active=new Set<string>(),control={},invocation={},source={root:"/cut",digest:"a".repeat(64)},font=Buffer.from("font"),shim={receipt:{version:1},recheck:async()=>{if(!active.has("shim"))throw Error("shim expired");events.push("shim-check");}},tool={path:"/tool",sha256:"b".repeat(64),observationSha256:"c".repeat(64),control,recheck:async()=>{if(!active.has("tool"))throw Error("tool expired");events.push("tool-check");}},context={workspace:"/workspace",dataRoot:"/private",invocation};
  const borrow=(name:string,body:Function,value:unknown)=>{if(row.failure===name)throw Error(name);active.add(name);events.push(name+"-open");return Promise.resolve().then(()=>body(value)).finally(()=>{active.delete(name);events.push(name+"-close");});};
  const ports={relative,isAbsolute,sep,createHash,realpathSync:(path:string)=>path,withRetainedLocalHubSourceV1:(_:unknown,__:unknown,body:Function)=>body(source),withLocalHubHostTaskV1:(_:unknown,__:unknown,body:Function)=>body(context),withRetainedHubFontArtifactV1:(_:unknown,__:unknown,body:Function)=>borrow("font",body,font),withRetainedHubPreview2ShimV1:(_:unknown,__:unknown,body:Function)=>borrow("shim",body,shim),withRetainedNativeTranspileV1:(_:unknown,__:unknown,___:unknown,____:unknown,body:Function)=>borrow("tool",body,tool),trustedBootstrapPluginModuleOwnedV1:async(...args:any[])=>{expect([...active].sort()).toEqual(["font","shim","tool"]);expect(args[8]).toEqual({font,shim,tool});if(row.failure==="producer")throw Error("producer");return "record";}};
  const run=new Function(...Object.keys(ports),code+";return withRetainedHubPluginModuleAssetsV1;")(...Object.values(ports)),allowed=Boolean(db.query("select ?='none'").values(row.failure)[0]![0]);expect(allowed).toBe(row.accepted);let consumed=false,late:Function|undefined;
  const action=Promise.resolve().then(()=>run({},control,async(produce:Function,identity:any)=>{late=produce;expect(new Ajv().validate(identitySchema,identity)).toBe(true);expect(identity.sourceDigest).toBe(source.digest);expect(identity.fontSha256).toBe(createHash("sha256").update(font).digest("hex"));const record=await produce({},row.failure==="stage"?"/outside":"/private/stage","/private/root","/private/work",{}, {},()=>{});consumed=true;expect(record).toBe("record");expect([...active].sort()).toEqual(["font","shim","tool"]);if(row.failure==="consume")throw Error("consume");return "done";}));
  if(allowed)await expect(action).resolves.toBe("done");else await expect(action).rejects.toThrow();expect(consumed).toBe(row.failure==="none"||row.failure==="consume");expect(active.size).toBe(0);if(late)await expect(late({},"/private/stage","/private/root","/private/work",{}, {},()=>{})).rejects.toThrow("borrow has settled");
 }}finally{db.close();}
});

test("ordinary module validates and borrows only the managed release font",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("module.ts",source,ts.ScriptTarget.Latest,true);
 const fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withTrustedBootstrapFontV1");
 if(!fn)throw Error("Actual managed font reader required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),db=new Database(":memory:");
 try{for(const row of fixture.ordinary){
  const events:string[]=[],invocation={},compiler={},font=Buffer.from("exact font"),file="asset.bin",artifact={path:"/managed",control:compiler,files:row.fault==="file"?["foreign"]: [file],recheck:async()=>{events.push("recheck");}};
  const ports={checkResourceLeaseControl:()=>{},createHash,join:(...parts:string[])=>parts.join("/"),FONT_ASSET:file,TRUSTED_PLUGIN_MODULE_FILE_MAX_BYTES:1024,trustedBootstrapReadRegular:(path:string)=>{expect(path).toBe("/managed/asset.bin");events.push("read");return font;},validateFontAsset:()=>{events.push("validate");if(row.fault==="bytes")throw Error("invalid font");},withInfiniteFontArtifactV1:async(workspace:string,mode:string,issued:unknown,control:unknown,body:Function)=>{expect([workspace,mode,issued,control]).toEqual(["/workspace","release",invocation,compiler]);return body(artifact);}};
  const run=new Function(...Object.keys(ports),code+";return withTrustedBootstrapFontV1;")(...Object.values(ports));
  const result=run("/workspace",invocation,compiler,async(bytes:Uint8Array,digest:string)=>{expect(bytes).toBe(font);expect(digest).toBe(createHash("sha256").update(font).digest("hex"));events.push("consume");return "done";});
  expect(Boolean(db.query("select ?='none'").values(row.fault)[0]![0])).toBe(row.accepted);
  if(row.accepted){await expect(result).resolves.toBe("done");expect(events).toEqual(["recheck","read","validate","consume","recheck"]);}else{await expect(result).rejects.toThrow();expect(events).not.toContain("consume");}
 }}finally{db.close();}
});
