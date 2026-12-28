/** 🧹️ Contract: the snapshot folder of a retired checkout (a `repo land` overlay that is gone) is removed together with empty stubs, while a folder whose live root still exists, whose lease a live process holds, or that is younger than the grace period stays.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {snapshotPruneOrphansV1} from "../../🪨️lane-store/🟦️.ts";

const lane=(parent:string,hash:string,liveRoot:string|undefined,owner?:number)=>{
 const base=join(parent,hash,"s");mkdirSync(join(base,"repo"),{recursive:true});
 if(liveRoot!==undefined)writeFileSync(join(base,"repo.receipt.json"),JSON.stringify({liveRoot}));
 if(owner!==undefined){mkdirSync(join(base,"repo.lock"));writeFileSync(join(base,"repo.lock","owner"),String(owner));}
 const old=new Date(Date.now()-3600_000);for(const path of [join(base,"repo"),join(base,"repo.receipt.json"),base,join(parent,hash)])if(existsSync(path))utimesSync(path,old,old);
};

test("orphan snapshot folders go, held and live ones stay",async()=>{
 const parent=mkdtempSync(join(tmpdir(),"semio-orphans-")),alive=join(parent,"alive-root");mkdirSync(alive);
 try{
  lane(parent,"aaaa",join(parent,"gone-root"));
  lane(parent,"bbbb",alive);
  lane(parent,"cccc",join(parent,"gone-root"),process.pid);
  lane(parent,"dddd",undefined);
  mkdirSync(join(parent,"eeee","s"),{recursive:true});utimesSync(join(parent,"eeee"),new Date(0),new Date(0));
  const gone=[...(await snapshotPruneOrphansV1(parent,Date.now()))].sort();
  expect(gone).toEqual(["aaaa","dddd","eeee"]);
  expect(existsSync(join(parent,"bbbb"))).toBe(true);
  expect(existsSync(join(parent,"cccc"))).toBe(true);
 }finally{rmSync(parent,{recursive:true,force:true});}
});


test("lane cleanup preserves sibling checkout generations",async()=>{
 const Ajv=(await import("ajv")).default,extra=await import("fs-extra"),cases=(await import("./custody.fixture.json")).default,schema=(await import("./custody.schema.json")).default;
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const row of cases){
  const home=mkdtempSync(join(tmpdir(),"semio-custody-")),environment={SEMIO_LAND_CACHE:home} as NodeJS.ProcessEnv,root=join(home,"gone-root"),{snapshotBaseV1,snapshotRetireBaseV1}=await import("../../🪨️lane-store/🟦️.ts");
  try{
   const computed=await snapshotBaseV1(root,environment),parent=join(computed,"../.."),folder=row.namespace?join(parent,row.namespace):join(computed,".."),base=join(folder,"s"),name=folder.split(/[\\/]/u).pop()!;
   mkdirSync(folder,{recursive:true});if(row.sibling){mkdirSync(join(folder,"c","cut"),{recursive:true});writeFileSync(join(folder,"c","cut","receipt"),"held checkout");}if(row.lane){mkdirSync(join(base,"repo"),{recursive:true});writeFileSync(join(base,"repo.receipt.json"),JSON.stringify({liveRoot:root}));}
   const old=new Date(0);if(row.lane){utimesSync(join(base,"repo"),old,old);utimesSync(base,old,old);}utimesSync(folder,old,old);
   const oracle=join(home,"oracle");await extra.copy(folder,oracle);let removed=false;if(!row.namespace){await extra.remove(join(oracle,"s"));const names=await extra.readdir(oracle);if(names.length===1&&names[0]===".metadata_never_index")await extra.remove(join(oracle,names[0]!));removed=true;try{await extra.rmdir(oracle);}catch(error){if(!["ENOTEMPTY","EEXIST"].includes((error as NodeJS.ErrnoException).code??""))throw error;removed=false;}}
   const actual=row.operation==="retire"?await snapshotRetireBaseV1(root,environment):(await snapshotPruneOrphansV1(parent,Date.now())).includes(name);
   expect(removed).toBe(row.folderRemoved);expect(actual).toBe(removed);expect(existsSync(folder)).toBe(await extra.pathExists(oracle));expect(existsSync(join(folder,"s"))).toBe(await extra.pathExists(join(oracle,"s")));expect(existsSync(join(folder,"c","cut","receipt"))).toBe(await extra.pathExists(join(oracle,"c","cut","receipt")));
  }finally{rmSync(home,{recursive:true,force:true});}
 }
});
