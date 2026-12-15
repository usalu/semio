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
