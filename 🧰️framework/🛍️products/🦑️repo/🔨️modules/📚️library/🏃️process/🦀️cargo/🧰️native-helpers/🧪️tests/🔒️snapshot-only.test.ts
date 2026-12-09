/** 🧭️ Contract: a snapshot-only build refuses, with one typed line naming the path, every observation anchor and every scheduler or preparation root outside its snapshot. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {schedulerSelectedManifestV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🟦️.ts";
import fixture from "./🔒️snapshot-only.json" with {type:"json"};
import {schedulerSourceRootV1} from "../🟦️.ts";
import {requireSnapshotOnlyRootsV1,snapshotOnlyLawV1,SnapshotOnlyRootErrorV1,type SnapshotOnlyRootKindV1} from "../🔒️snapshot-only/🟦️.ts";

const withRoots=(body:(roots:Readonly<Record<string,string>>)=>void)=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"snapshot-only-")),roots={origin:join(base,"origin"),snapshot:join(base,"cut")};
 try{
  for(const [name,files] of Object.entries(fixture.files))for(const [path,text] of Object.entries(files)){const file=join(roots[name as "origin"|"snapshot"],path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  body(roots);
 }finally{rmSync(base,{recursive:true,force:true});}
};
const optionsOf=(roots:Readonly<Record<string,string>>,name:string)=>{const row=(fixture.options as Record<string,{sourceRoot?:string;liveSourceOrigin?:boolean}>)[name]!;return{...(row.sourceRoot?{sourceRoot:roots[row.sourceRoot]!}:{}),...(row.liveSourceOrigin?{liveSourceOrigin:{}}:{})};};
const pathOf=(roots:Readonly<Record<string,string>>,root:string,path:string)=>path===""?roots[root]!:join(roots[root]!,path);

test("only a snapshot-only build is bound by the law",()=>withRoots(roots=>{
 for(const name of fixture.binding)expect(snapshotOnlyLawV1(roots.origin!,optionsOf(roots,name))).toEqual({snapshot:roots.snapshot!,origin:roots.origin!});
 for(const name of fixture.unbound)expect(snapshotOnlyLawV1(roots.origin!,optionsOf(roots,name)),name).toBeUndefined();
}));

for(const row of fixture.refusals)test("refuses "+row.name+" naming the path",()=>withRoots(roots=>{
 const law=snapshotOnlyLawV1(roots.origin!,optionsOf(roots,"snapshot-only")),path=pathOf(roots,row.root,row.path),kind=row.kind as SnapshotOnlyRootKindV1;
 let caught:unknown;try{requireSnapshotOnlyRootsV1(law,{[kind]:path});}catch(error){caught=error;}
 expect(caught).toBeInstanceOf(SnapshotOnlyRootErrorV1);
 const error=caught as SnapshotOnlyRootErrorV1;
 expect([error.kind,error.path,error.code]).toEqual([kind,path,"snapshot-only-root"]);
 expect(error.message.split("\n")[0]).toContain(kind+" outside its snapshot: "+path);
}));

for(const row of fixture.admissions)test("admits "+row.kind+" under the snapshot",()=>withRoots(roots=>{
 expect(()=>requireSnapshotOnlyRootsV1(snapshotOnlyLawV1(roots.origin!,optionsOf(roots,"snapshot-only")),{[row.kind]:pathOf(roots,row.root,row.path)})).not.toThrow();
}));

test("a scheduler rooted at the origin of a snapshot-only build is refused, the one rooted at the snapshot passes, and unbound builds keep the origin",()=>withRoots(roots=>{
 const law=snapshotOnlyLawV1(roots.origin!,optionsOf(roots,"snapshot-only")),args=fixture.arguments,schedulerRoots=(root:string)=>({"scheduler-cwd":root,"scheduler-manifest":schedulerSelectedManifestV1(args,root)});
 expect(()=>requireSnapshotOnlyRootsV1(law,schedulerRoots(roots.origin!))).toThrow(roots.origin!);
 expect(()=>requireSnapshotOnlyRootsV1(law,schedulerRoots(schedulerSourceRootV1(roots.origin!,optionsOf(roots,"snapshot-only"))))).not.toThrow();
 for(const name of fixture.unbound)expect(()=>requireSnapshotOnlyRootsV1(snapshotOnlyLawV1(roots.origin!,optionsOf(roots,name)),schedulerRoots(schedulerSourceRootV1(roots.origin!,optionsOf(roots,name))))).not.toThrow();
}));
