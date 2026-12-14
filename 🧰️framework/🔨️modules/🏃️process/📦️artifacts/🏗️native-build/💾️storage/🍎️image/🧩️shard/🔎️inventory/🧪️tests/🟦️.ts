import {describe,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {inventoryNativeImageShardMountsV1,parseNativeImageMountTableV1,readNativeImageMountTableV1} from "../🟦️.ts";

const layout=(id:string)=>({id,key:id,directory:`/cache/${id}`,image:`/cache/${id}/fixed.dmg`,receipt:`/cache/${id}/image.json`,mountPoint:id==="home"?"/cache/m":`/cache/m/${id}`,leaseResource:`lease:${id}`});
const parent=layout("home"),a=layout("a"),b=layout("b");
const row=(l:typeof parent,n:number)=>({"image-path":l.image,"system-entities":[{"dev-entry":`/dev/disk${n}`},{"dev-entry":`/dev/disk${n}s1`,"mount-point":l.mountPoint}]});
const table="/dev/disk10s1 on /cache/m (apfs, local)\n/dev/disk11s1 on /cache/m/a (apfs, local)\n";
const input=()=>({parent,layouts:[a,b],information:{images:[row(parent,10),row(a,11)]},mountTable:table});

describe("nested mount inventory",()=>{
 test("correlates exact kernel and image mappings and leaves unmounted declared shards alone",()=>{
  expect(inventoryNativeImageShardMountsV1(input())).toEqual({parent:{layout:parent,device:"/dev/disk10"},children:[{layout:a,device:"/dev/disk11"}]});
  expect(parseNativeImageMountTableV1(table)).toEqual([{source:"/dev/disk10s1",mountPoint:"/cache/m"},{source:"/dev/disk11s1",mountPoint:"/cache/m/a"}]);
  const db=new Database(":memory:");db.run("create table ledger (image text, mount text, device text)");db.run("create table mounts (source text, mount text)");
  for(const [l,n] of [[parent,10],[a,11],[b,12]] as const)db.run("insert into ledger values (?, ?, ?)",[l.image,l.mountPoint,`/dev/disk${n}`]);
  for(const entry of parseNativeImageMountTableV1(table))db.run("insert into mounts values (?, ?)",[entry.source,entry.mountPoint]);
  expect(db.query("select ledger.image, ledger.device from ledger join mounts using (mount) order by ledger.mount").all()).toEqual([parent,a].map((l,i)=>({image:l.image,device:`/dev/disk${10+i}`})));db.close();
 });
 test("rejects unknown, hidden, mismatched and duplicate mounts",()=>{
  for(const changed of [
   {...input(),mountTable:table+"/dev/disk12s1 on /cache/m/foreign (apfs, local)\n"},
   {...input(),mountTable:table.replace("disk11s1","disk12s1")},
   {...input(),mountTable:table+"/dev/disk11s1 on /cache/m/a (apfs, local)\n"},
   {...input(),information:{images:[row(parent,10),row(a,11),row(a,12)]}},
   {...input(),information:{images:[row(parent,10),row(a,11),row(b,12)]}},
   {...input(),information:{images:[row(parent,10),row(a,11),row(b,11)]}},
   {...input(),mountTable:table+"broken\n"},
  ]) expect(()=>inventoryNativeImageShardMountsV1(changed)).toThrow();
 });
 test("uses the owned runner for a read-only mount snapshot",async()=>{
  const calls:unknown[]=[];expect(await readNativeImageMountTableV1(async(p,args)=>{calls.push([p,args]);return table;})).toBe(table);
  expect(calls).toEqual([["/sbin/mount",[]]]);
 });
});
