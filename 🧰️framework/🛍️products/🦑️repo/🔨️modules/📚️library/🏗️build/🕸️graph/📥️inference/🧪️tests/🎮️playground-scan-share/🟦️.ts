/** 🎮️ Contract: the playground component scan of a catalog runs once per catalog digest. A later call replays exactly the observations the scan was made from, so the inference that asks again observes what it observed before, and a manifest that moved is scanned again. */
import{afterAll,expect,test}from"bun:test";
import{createRequire}from"node:module";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{parseCatalogBuildContributionV1}from"@semio-tech/plugin-registry-publication/build";

const require=createRequire(import.meta.url),toml=require("@iarna/toml");
const inference=await import("../../🟨️.mjs") as any;await inference.libraryBootstrap;
const targets=await import("../../🎮️playground-targets/🟨️.mjs") as any,observation=await import("../../../../👁️observation/🟨️.mjs") as any;
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const sleep=(ms:number)=>new Promise<void>(resolve=>setTimeout(resolve,ms));
const rowsOf=(rows:readonly {kind:string;path:string;fact:unknown}[])=>rows.map(row=>JSON.stringify([row.kind,row.path,row.fact])).sort();
const capture=(run:()=>Promise<unknown>)=>observation.observeInferenceSnapshotV1(()=>observation.captureObservedSourceInputsV1(run,undefined,false)) as Promise<{value:any;observations:{kind:string;path:string;fact:unknown}[]}>;
const contributions=[parseCatalogBuildContributionV1({version:1,publication:{version:1,ownerRoot:"catalog/publication",outputRoot:"catalog/publication/output",contributions:[{ownerRoot:"components",packageRoots:["components"]}]},projectRoot:"catalog",project:"catalog",generateTarget:"generate",inputs:[]})];
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const manifest=(id:string,variant:string)=>toml.stringify({package:{name:id,version:"0.0.0",metadata:{component:{package:"semio:"+id},semio:{"component-kind":"plugin",playground:[{variant,ports:{wgpu:12345}}]}}}});
const catalog=()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"playground-scan-")));roots.push(root);
 put(root,"components/a/Cargo.toml",manifest("a","one"));put(root,"components/b/Cargo.toml",manifest("b","two"));
 put(root,"components/b/📋️project.json",JSON.stringify({name:"b-project"}));
 return{root,files:["components/a/Cargo.toml","components/b/Cargo.toml","components/readme.txt"]};
};
const scan=(root:string,files:string[],beats:string[]=[])=>capture(()=>targets.playgroundComponentScanV1(files,root,contributions,async()=>{beats.push("beat");}));
const shape=(value:any)=>({components:[...value.components].map(([id,row]:any)=>[id,row.cratePath,row.project]),playgrounds:value.playgrounds.map((row:any)=>[row.variant,row.pluginId,row.cratePath]),projects:[...value.projectOwners.keys()].sort()});

test("the scan of one catalog digest runs once and its hit replays the rows of the original scan",async()=>{
 const{root,files}=catalog(),before=targets.playgroundComponentScanCountsV1();
 const first=await scan(root,files);
 const mid=targets.playgroundComponentScanCountsV1();
 expect({computed:mid.computed-before.computed,reused:mid.reused-before.reused}).toEqual({computed:1,reused:0});
 const second=await scan(root,files);
 const after=targets.playgroundComponentScanCountsV1();
 expect({computed:after.computed-before.computed,reused:after.reused-before.reused}).toEqual({computed:1,reused:1});
 expect(first.observations.length).toBeGreaterThan(0);
 expect(rowsOf(second.observations)).toEqual(rowsOf(first.observations));
 expect(shape(second.value)).toEqual(shape(first.value));
 expect(shape(first.value).components).toEqual([["a","components/a","a"],["b","components/b","b-project"]]);
});

test("the replayed rows equal the rows of an independent uncached scan of the same files",async()=>{
 const{root,files}=catalog();
 await scan(root,files);
 const hit=await scan(root,files),fresh=await scan(root,[...files,"components/unrelated.md"]);
 expect(fresh.observations.length).toBeGreaterThan(0);
 expect(rowsOf(hit.observations)).toEqual(rowsOf(fresh.observations));
 expect(shape(hit.value)).toEqual(shape(fresh.value));
});

test("a hit hands out its own maps and arrays, and another catalog digest never shares",async()=>{
 const{root,files}=catalog();
 const first=await scan(root,files);first.value.components.clear();first.value.playgrounds.length=0;first.value.projectOwners.clear();
 const second=await scan(root,files);
 expect(shape(second.value).components.length).toBe(2);expect(second.value.playgrounds.length).toBe(2);
 const other=await scan(root,files.slice(0,1)),counts=targets.playgroundComponentScanCountsV1();
 expect(shape(other.value).components).toEqual([["a","components/a","a"]]);
 expect(counts.kept).toBeLessThanOrEqual(4);
});

test("a manifest that moved is scanned again and the new answer is the one served afterwards",async()=>{
 const{root,files}=catalog();
 await scan(root,files);const before=targets.playgroundComponentScanCountsV1();
 await sleep(30);put(root,"components/a/Cargo.toml",manifest("a","three"));
 const moved=await scan(root,files),mid=targets.playgroundComponentScanCountsV1();
 expect(moved.value.playgrounds.map((row:any)=>row.variant).sort()).toEqual(["three","two"]);
 expect({computed:mid.computed-before.computed,reused:mid.reused-before.reused}).toEqual({computed:1,reused:0});
 const again=await scan(root,files),after=targets.playgroundComponentScanCountsV1();
 expect(again.value.playgrounds.map((row:any)=>row.variant).sort()).toEqual(["three","two"]);
 expect({computed:after.computed-before.computed,reused:after.reused-before.reused}).toEqual({computed:1,reused:1});
});

test("a hit still reports progress once, so a cancelled inference stays cancellable",async()=>{
 const{root,files}=catalog(),beats:string[]=[];
 await scan(root,files);const miss=beats.length;
 await scan(root,files,beats);
 expect(beats.length-miss).toBe(1);
});
