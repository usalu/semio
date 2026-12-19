/** 🩹️ Contract: the real capture goes around a torn live tree (an import whose target a peer has not replicated yet) and records the hole; without a proven snapshot the same tear still refuses.
 * @see ../../🟦️.ts the pure decision, ../../../🟦️.ts the capture */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedHeldV1,nxAuthorizerCapturedHolesV1}from"../../../🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const tree=(files:Record<string,string>)=>{const root=mkdtempSync(join(tmpdir(),"semio-torn-"));roots.push(root);for(const[path,text]of Object.entries(files)){mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),text);}return root;};
const proven=(files:Record<string,string>)=>(path:string)=>path in files?new TextEncoder().encode(files[path]!):undefined;
const paths=(captured:Awaited<ReturnType<typeof captureNxAuthorizerSourcesV1>>)=>captured.manifest.sources.map(row=>row.path);

test("an importer of a file that did not replicate is held at its proven bytes and the hole names the exact path",async()=>{
 const root=tree({"t/door.ts":'import"./a.ts";import"./b.ts";',"t/a.ts":'import"./gone.ts";',"t/b.ts":"export const b=1;"});
 const captured=await captureNxAuthorizerSourcesV1(root,"t/door.ts",new AbortController().signal,{proven:proven({"t/a.ts":"export const a=1;","t/b.ts":"export const b=0;"})});
 expect(paths(captured)).toEqual(["t/a.ts","t/b.ts","t/door.ts"]);
 expect([...nxAuthorizerCapturedHeldV1(captured).keys()]).toEqual(["t/a.ts"]);
 expect(nxAuthorizerCapturedHolesV1(captured)).toEqual([{path:"t/gone.ts",importer:"t/a.ts",reason:"importer-held-at-proven-bytes"}]);
});

test("a missing target with proven bytes is read from them and fingerprinted as a hole",async()=>{
 const root=tree({"t/door.ts":'import"./a.ts";'});
 const captured=await captureNxAuthorizerSourcesV1(root,"t/door.ts",new AbortController().signal,{proven:proven({"t/a.ts":"export const a=1;"})});
 expect(paths(captured)).toEqual(["t/a.ts","t/door.ts"]);
 expect(nxAuthorizerCapturedHolesV1(captured)).toEqual([{path:"t/a.ts",importer:"t/door.ts",reason:"proven-bytes-for-absent-file"}]);
});

test("a new importer without proven bytes leaves the closure and its importer is held",async()=>{
 const root=tree({"t/door.ts":'import"./fresh.ts";',"t/fresh.ts":'import"./gap.ts";'});
 const captured=await captureNxAuthorizerSourcesV1(root,"t/door.ts",new AbortController().signal,{proven:proven({"t/door.ts":"export const d=1;"})});
 expect(paths(captured)).toEqual(["t/door.ts"]);
 expect(nxAuthorizerCapturedHolesV1(captured).map(hole=>hole.reason)).toEqual(["importer-held-at-proven-bytes","importer-left-the-closure"]);
});

test("without a proven snapshot the tear still refuses and an intact tree records no hole",async()=>{
 const torn=tree({"t/door.ts":'import"./gone.ts";'});
 await expect(captureNxAuthorizerSourcesV1(torn,"t/door.ts",new AbortController().signal,{})).rejects.toThrow();
 const intact=tree({"t/door.ts":'import"./a.ts";',"t/a.ts":"export const a=1;"});
 const captured=await captureNxAuthorizerSourcesV1(intact,"t/door.ts",new AbortController().signal,{proven:proven({})});
 expect(nxAuthorizerCapturedHolesV1(captured)).toEqual([]);
});

test("a dangling node_modules link of a workspace package is answered by the workspace manifests",async()=>{
 const root=tree({"package.json":JSON.stringify({name:"w",private:true,workspaces:["pk/lib"]}),"pk/lib/package.json":JSON.stringify({name:"@x/lib",version:"1.0.0",private:true,type:"module",exports:"./index.ts"}),"pk/lib/index.ts":"export const lib=1;","t/door.ts":'import"@x/lib";'});
 mkdirSync(join(root,"node_modules/@x"),{recursive:true});symlinkSync(join(root,"pk/gone"),join(root,"node_modules/@x/lib"));
 const captured=await captureNxAuthorizerSourcesV1(root,"t/door.ts",new AbortController().signal,{proven:proven({})});
 expect(paths(captured)).toContain("pk/lib/index.ts");
 expect(nxAuthorizerCapturedHolesV1(captured)).toEqual([{path:"@x/lib",importer:"t/door.ts",reason:"workspace-source-for-dangling-link"}]);
 await expect(captureNxAuthorizerSourcesV1(root,"t/door.ts",new AbortController().signal,{})).rejects.toThrow();
});
