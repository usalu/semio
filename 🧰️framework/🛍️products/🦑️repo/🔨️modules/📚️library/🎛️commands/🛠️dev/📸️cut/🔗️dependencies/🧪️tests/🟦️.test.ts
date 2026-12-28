import{errorTextV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {tmpdir} from "node:os";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {createRequire} from "node:module";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {landBindDependenciesV1,type LandBindingMutationV1} from "../../../../../🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import {requireBoundedWorkspaceBindingPathsV1,requirePinnedWorkspaceBindingsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {materializePlaygroundSourceOverlayV1} from "../../🪟️overlay/🟦️.ts";
import {shortLandOverlayProjectedRootV1} from "../../🪟️overlay/📏️short/🟦️.ts";
import {withOwnedPlaygroundSourceCutV1,preflightOwnedPlaygroundSourceOverlayV1} from "../../🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {createRequestedIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import ts from "typescript";
import {Database} from "bun:sqlite";
import inventoryFixture from "./inventory.json" with {type:"json"};
import generatedFixture from "./🔣️generated.json" with {type:"json"};
import stateFixture from "./🔣️state.json" with {type:"json"};

test("workspace package bindings stay in the captured overlay",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);const independent=createRequire(import.meta.url)("resolve") as {sync:(name:string,options:{basedir:string})=>string};
 const base=tmpdir();mkdirSync(base,{recursive:true});
 for(const row of fixture.cases){const directory=mkdtempSync(join(base,"bind-")),live=join(directory,"live"),overlay=join(directory,"overlay");try{mkdirSync(join(live,"packages","one"),{recursive:true});mkdirSync(join(live,"node_modules","@fixture"),{recursive:true});mkdirSync(overlay,{recursive:true});writeFileSync(join(live,"packages","one","package.json"),'{"name":"@fixture/one","main":"index.js"}');writeFileSync(join(live,"packages","one","index.js"),"module.exports='live'");symlinkSync(join(live,"packages","one"),join(live,"node_modules","@fixture","one"),"junction");if(row.captured){mkdirSync(join(overlay,"packages","one"),{recursive:true});writeFileSync(join(overlay,"packages","one","package.json"),'{"name":"@fixture/one","main":"index.js"}');writeFileSync(join(overlay,"packages","one","index.js"),"module.exports='cut'");}if(row.bind)landBindDependenciesV1(live,overlay);else symlinkSync(join(live,"node_modules"),join(overlay,"node_modules"),"junction");let accepted=true;try{requirePinnedWorkspaceBindingsV1(live,overlay);}catch{accepted=false;}expect(accepted,row.name).toBe(row.accepted);const resolved=independent.sync("@fixture/one",{basedir:overlay});expect(readFileSync(resolved,"utf8")).toBe(row.accepted?"module.exports='cut'":"module.exports='live'");}finally{rmSync(directory,{recursive:true,force:true});}}
});

test("binding refuses overlong paths before creating any package link",()=>{
 const base=tmpdir();mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,"bind-")),live=join(directory,"l"),overlay=join(directory,"x".repeat(245-directory.length-1));
 try{mkdirSync(join(live,"node_modules","@fixture","one"),{recursive:true});mkdirSync(overlay);expect(overlay.length).toBeLessThanOrEqual(256);expect(()=>requireBoundedWorkspaceBindingPathsV1(live,overlay)).toThrow("256");expect(existsSync(join(overlay,"node_modules"))).toBe(false);}finally{rmSync(directory,{recursive:true,force:true});}
});

test("overlay production retains the land workspace while its body runs",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("owner.ts",source,ts.ScriptTarget.Latest,true),owner=file.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withOwnedPlaygroundSourceOverlayV1");expect(owner).toBeDefined();const body=owner!.getText(file);expect(body.indexOf("withShortLandSourceOverlayV1(")).toBeGreaterThan(-1);expect(body.indexOf("materializePlaygroundSourceOverlayV1(")).toBeGreaterThan(body.indexOf("withShortLandSourceOverlayV1("));expect(body.indexOf("await body(")).toBeGreaterThan(body.indexOf("materializePlaygroundSourceOverlayV1("));
});

test("copied source overlay resolves a captured package and cleans up",async()=>{
 const base=tmpdir();mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,"bind-")),live=join(directory,"live"),overlay=join(directory,"overlay"),argv=["dev","playground","s","react","prototype","--source-cut"];
 try{mkdirSync(join(live,"packages","one"),{recursive:true});mkdirSync(join(live,"node_modules","@fixture"),{recursive:true});writeFileSync(join(live,"packages","one","package.json"),'{"name":"@fixture/one","main":"index.js"}');writeFileSync(join(live,"packages","one","index.js"),"module.exports='captured'");symlinkSync(join(live,"packages","one"),join(live,"node_modules","@fixture","one"),"junction");const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:cut-copy",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{writeFileSync(join(live,"packages","one","index.js"),"module.exports='live'");const inventory:LandBindingMutationV1[]=[];await materializePlaygroundSourceOverlayV1(live,cut.sourceRoot,cut.sourceDigest,overlay,control,inventory);expect(new Set(inventory.map(item=>item.path)).size).toBe(inventory.length);for(const item of inventory)if(item.kind==="link")expect(readlinkSync(join(overlay,item.path))).toBe(item.target);const independent=createRequire(import.meta.url)("resolve") as {sync:(name:string,options:{basedir:string})=>string};expect(readFileSync(independent.sync("@fixture/one",{basedir:overlay}),"utf8")).toBe("module.exports='captured'");const stop=new AbortController(),cancelled=createRequestedIssuedResourceControlV1(control,0,stop.signal),reason=Error("overlay cancelled"),second=join(directory,"cancelled");stop.abort(reason);await expect(materializePlaygroundSourceOverlayV1(live,cut.sourceRoot,cut.sourceDigest,second,cancelled)).rejects.toBe(reason);expect(existsSync(second)).toBe(false);}));}finally{rmSync(directory,{recursive:true,force:true});}expect(existsSync(overlay)).toBe(false);
});

test("captured cut excludes encoded administrative junk and reports actual overlong destination",async()=>{
 const base=tmpdir();mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,"bind-")),live=join(directory,"live"),argv=["dev","playground","s","react","prototype","--source-cut"];
 try{
  mkdirSync(join(live,".%F0%9F%A7%ACsemio"),{recursive:true});writeFileSync(join(live,".%F0%9F%A7%ACsemio","junk"),"junk");mkdirSync(join(live,"src"));mkdirSync(join(live,"abcdefghijklmnop"));writeFileSync(join(live,"src","eligible"),"source");mkdirSync(join(live,"pkg","📤️dist"),{recursive:true});mkdirSync(join(directory,"published"));symlinkSync(join(directory,"published"),join(live,"pkg","dist"),"junction");symlinkSync(join(directory,"published"),join(live,"pkg","📤️dist","prototype"),"junction");
  const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:cut-encoded",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{
   expect(existsSync(join(cut.sourceRoot,".%F0%9F%A7%ACsemio"))).toBe(false);expect(readFileSync(join(cut.sourceRoot,"src","eligible"),"utf8")).toBe("source");
   using oracle=new Database(":memory:");const query=oracle.query("select exists(select 1 from json_each(?) where value in ('dist','📤️dist')) as omitted");for(const item of generatedFixture.cases){expect(!existsSync(join(cut.sourceRoot,...item.path.split("/")))).toBe(item.omitted);expect(Boolean((query.get(JSON.stringify(item.path.split("/"))) as {omitted:number}).omitted)).toBe(item.omitted);}
   await preflightOwnedPlaygroundSourceOverlayV1(original,cut,control);await expect(preflightOwnedPlaygroundSourceOverlayV1(original,{...cut},control)).rejects.toThrow("actual-held-playground-source-cut-required");
   const previous=process.env.SEMIO_LAND_CACHE;try{process.env.SEMIO_LAND_CACHE=join(directory,"a");const delta=240-shortLandOverlayProjectedRootV1(live).length;process.env.SEMIO_LAND_CACHE=join(directory,"a".repeat(delta+1));expect(shortLandOverlayProjectedRootV1(live).length).toBe(240);await expect(preflightOwnedPlaygroundSourceOverlayV1(original,cut,control)).rejects.toThrow("abcdefghijklmnop");}finally{if(previous===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=previous;}
   const output=join(directory,"x".repeat(250-directory.length-1));let failure:unknown;try{await materializePlaygroundSourceOverlayV1(live,cut.sourceRoot,cut.sourceDigest,output,control);}catch(error){failure=error;}
   expect(errorTextV1(failure,"en")).toContain("Playground overlay path exceeds 256 characters");expect(errorTextV1(failure,"en")).toContain(output);expect(errorTextV1(failure,"en")).toContain('"length":');
  }));
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("preflight rejects a captured non-package link escaping the overlay",async()=>{
 const base=tmpdir();mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,"bind-")),live=join(directory,"live"),argv=["dev","playground","s","react","prototype","--source-cut"];
 try{
  mkdirSync(join(live,"src"),{recursive:true});writeFileSync(join(directory,"outside"),"outside");symlinkSync("../../outside",join(live,"src","external"));
  const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:cut-link",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{
   await expect(preflightOwnedPlaygroundSourceOverlayV1(original,cut,control)).rejects.toThrow("playground-source-link-escapes-the-overlay");
  }));
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("overlay excludes only checkout-owned mutable root state and still rejects other extras",async()=>{
 const base=tmpdir();mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,"bind-")),live=join(directory,"live"),argv=["dev","playground","s","react","prototype","--source-cut"];
 try{
  mkdirSync(join(live,"src"),{recursive:true});mkdirSync(join(live,"node_modules"));writeFileSync(join(live,"src","eligible"),"captured");
  const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:cut-state",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{
   using oracle=new Database(":memory:");const same=oracle.query("select ? = ? as equal");expect((same.get(stateFixture.root,".cache") as {equal:number}).equal).toBe(1);expect((same.get(stateFixture.nested,".cache") as {equal:number}).equal).toBe(0);
   mkdirSync(join(cut.sourceRoot,stateFixture.root,"f"),{recursive:true});writeFileSync(join(cut.sourceRoot,stateFixture.root,stateFixture.file),"mutable");
   const output=join(directory,"overlay");await materializePlaygroundSourceOverlayV1(live,cut.sourceRoot,cut.sourceDigest,output,control);expect(existsSync(join(output,stateFixture.root))).toBe(false);expect(readFileSync(join(output,"src","eligible"),"utf8")).toBe("captured");
   mkdirSync(join(cut.sourceRoot,stateFixture.nested,"f"),{recursive:true});writeFileSync(join(cut.sourceRoot,stateFixture.nested,stateFixture.file),"extra");await expect(materializePlaygroundSourceOverlayV1(live,cut.sourceRoot,cut.sourceDigest,join(directory,"other"),control)).rejects.toThrow("playground-overlay-differs-from-its-source-cut");
  }));
 }finally{rmSync(directory,{recursive:true,force:true});}
});


test("generated Vite cache is private while package links remain pinned",()=>{
 const fixture=JSON.parse(readFileSync(new URL("./🔣️vite.json",import.meta.url),"utf8"));
 expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["name","generated"],properties:{name:{type:"string"},generated:{type:"boolean"}},additionalProperties:false}}},additionalProperties:false},fixture)).toBe(true);
 using oracle=new Database(":memory:");const equal=oracle.query("select ? in ('.vite','.vite-temp') as generated");for(const item of fixture.cases)expect(Boolean((equal.get(item.name) as {generated:number}).generated)).toBe(item.generated);
 const directory=mkdtempSync(join(tmpdir(),"vite-bind-")),live=join(directory,"live"),overlay=join(directory,"overlay");
 try{
  mkdirSync(join(directory,"bin"));
  for(const folder of ["","nested"]){const source=join(live,folder,"node_modules"),target=join(overlay,folder,"node_modules");for(const name of fixture.cases.filter((row:{generated:boolean})=>row.generated).map((row:{name:string})=>row.name)){mkdirSync(join(source,name),{recursive:true});mkdirSync(target,{recursive:true});symlinkSync(join(source,name),join(target,name),"junction");}symlinkSync(join(directory,"bin"),join(source,".vite-temp-other"),"junction");symlinkSync(join(directory,"bin"),join(source,".bin"),"junction");mkdirSync(join(live,"packages",folder||"root"),{recursive:true});symlinkSync(join(live,"packages",folder||"root"),join(source,"package"),"junction");mkdirSync(join(overlay,"packages",folder||"root"),{recursive:true});landBindDependenciesV1(live,overlay,undefined,folder);for(const row of fixture.cases.filter((row:{generated:boolean})=>row.generated))expect(existsSync(join(target,row.name))).toBe(false);expect(existsSync(join(target,".bin"))).toBe(true);expect(existsSync(join(target,".vite-temp-other"))).toBe(true);}
  requirePinnedWorkspaceBindingsV1(live,overlay);
  const target=join(overlay,"nested","node_modules","package");rmSync(target);symlinkSync(join(live,"packages","nested"),target,"junction");expect(()=>requirePinnedWorkspaceBindingsV1(live,overlay)).toThrow("workspace-dependency-escapes-captured-overlay");
 }finally{rmSync(directory,{recursive:true,force:true});}
});




 test("binding inventory describes its exact directory and link writes",()=>{
 const directory=mkdtempSync(join(tmpdir(),"inventory-")),live=join(directory,"live"),overlay=join(directory,"overlay"),inventory:LandBindingMutationV1[]=[];
 try{mkdirSync(join(live,"node_modules","@scope","package"),{recursive:true});mkdirSync(overlay);landBindDependenciesV1(live,overlay,undefined,"",undefined,inventory);expect<{kind:string;path:string}[]>(inventory.map(item=>({kind:item.kind,path:item.path}))).toEqual(inventoryFixture);for(const item of inventory)if(item.kind==="link")expect(readlinkSync(join(overlay,item.path))).toBe(item.target);}
 finally{rmSync(directory,{recursive:true,force:true});}
});


test("preflight accepts only exact owner-derived generated output aliases",async()=>{
 const {inspectPlaygroundOverlayLinkV1}=await import("../../🪟️overlay/📏️preflight/🟦️.ts"),{createHash}=await import("node:crypto");
 const directory=mkdtempSync(join(tmpdir(),"generated-preflight-")),source=join(directory,"source"),root=join(directory,"overlay"),products=join(directory,"products"),path="pkg/dist",key=createHash("sha256").update("pkg").digest("hex").slice(0,32),target=join(products,"a","ts",key,"prototype","out");
 const envelope=createScriptProcessEnvelope({version:1,owner:"test:generated-link",maximumElapsedMilliseconds:10000},{fixture:"generated-link"},Date.now());
 try{mkdirSync(join(source,"pkg"),{recursive:true});symlinkSync(target,join(source,path));await withScriptProcessEnvelope(envelope,async invocation=>{const {createIssuedResourceControlV1}=await import("@semio-tech/process/routing");const control=createIssuedResourceControlV1(invocation,"test:generated-link",0);await inspectPlaygroundOverlayLinkV1(source,root,path,target,control,[products]);rmSync(join(source,path));symlinkSync(join(directory,"foreign"),join(source,path));await expect(inspectPlaygroundOverlayLinkV1(source,root,path,target,control,[products])).rejects.toThrow("playground-source-link-escapes-the-overlay");await expect(inspectPlaygroundOverlayLinkV1(source,root,path,join(products,"a","ts","0".repeat(32),"prototype","out"),control,[products])).rejects.toThrow("playground-source-link-escapes-the-overlay");});}finally{rmSync(directory,{recursive:true,force:true});}
});
