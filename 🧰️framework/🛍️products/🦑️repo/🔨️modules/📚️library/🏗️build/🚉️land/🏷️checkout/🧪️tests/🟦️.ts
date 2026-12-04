import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,readdirSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {realDiskWritersV1} from "../../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts";
import {landBuildOverlayV1,landOverlayRootV1} from "../../🪟️overlay/🟦️.ts";
import {LAND_CHECKOUT_PROTOCOL_V1,landCheckoutGoneV1,landCheckoutRecordPathV1,landCheckoutIdentityV1,landOverlayBaseLockedV1,landOverlayBaseOrphanedV1,readLandCheckoutRecordV1,writeLandCheckoutRecordV1} from "../🟦️.ts";

/** 🏷️ Contract: the scratch overlays of a checkout are removed together once the checkout is gone (its root vanished or is another directory), never while a live process holds one, and never for a base that names no checkout.
 * @see ../🟦️.ts */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const fresh=():string=>{const path=mkdtempSync(join(tmpdir(),"land-checkout-"));scratch.push(path);return path;};
const never=():boolean=>false;
const lock=(base:string,lane:string,pid:number)=>{mkdirSync(join(base,lane+LAND_CHECKOUT_PROTOCOL_V1.lockSuffix),{recursive:true});writeFileSync(join(base,lane+LAND_CHECKOUT_PROTOCOL_V1.lockSuffix,LAND_CHECKOUT_PROTOCOL_V1.lockPidName),String(pid));};

test("the judgment of a record is a table: gone only when the root vanished or is another directory, and a base without a record is never gone",()=>{
 const record={version:1,root:"/r",dev:7,ino:42} as const;
 const rows:[typeof record|null,{dev:number;ino:number}|null,boolean][]=[[record,{dev:7,ino:42},false],[record,null,true],[record,{dev:7,ino:43},true],[record,{dev:8,ino:42},true],[null,null,false],[null,{dev:1,ino:1},false]];
 for(const [row,current,expected] of rows)expect(landCheckoutGoneV1(row,current),JSON.stringify([row,current])).toBe(expected);
});

test("the record is written atomically with the real identity of the root, only when it changes, and read back",()=>{
 const root=fresh(),base=join(fresh(),"base");mkdirSync(base);
 writeLandCheckoutRecordV1(base,root);
 const identity=landCheckoutIdentityV1(root)!,record=readLandCheckoutRecordV1(base)!;
 expect(record).toEqual({version:1,root,dev:identity.dev,ino:identity.ino});
 const path=landCheckoutRecordPathV1(base),before=readFileSync(path,"utf8");
 utimesSync(path,1,1);writeLandCheckoutRecordV1(base,root);
 expect(readFileSync(path,"utf8")).toBe(before);
 writeLandCheckoutRecordV1(base,join(root,"missing"));expect(readLandCheckoutRecordV1(base)).toEqual(record);
 writeFileSync(path,"{broken");expect(readLandCheckoutRecordV1(base)).toBeNull();
 writeFileSync(path,JSON.stringify({version:1,root:"/x",dev:1.5,ino:2}));expect(readLandCheckoutRecordV1(base)).toBeNull();
});

test("a lock of a live process protects the base, a lock of a dead one does not",()=>{
 const base=fresh();
 expect(landOverlayBaseLockedV1(base,never)).toBe(false);
 lock(base,"H1",111);lock(base,"H2",222);writeFileSync(join(base,"stray.lock"),"file");
 expect(landOverlayBaseLockedV1(base,pid=>pid===222)).toBe(true);
 expect(landOverlayBaseLockedV1(base,never)).toBe(false);
 expect(landOverlayBaseLockedV1(join(base,"absent"),()=>true)).toBe(false);
});

test("a base is orphaned when its checkout vanished or was replaced and nothing holds it",()=>{
 const live=fresh(),home=fresh(),base=join(home,"b");mkdirSync(base);
 writeLandCheckoutRecordV1(base,live);
 expect(landOverlayBaseOrphanedV1(base,never)).toBe(false);
 renameSync(live,live+"-moved");scratch.push(live+"-moved");
 expect(landOverlayBaseOrphanedV1(base,never)).toBe(true);
 expect(landOverlayBaseOrphanedV1(base,()=>true)).toBe(true);
 lock(base,"H3",333);
 expect(landOverlayBaseOrphanedV1(base,pid=>pid===333)).toBe(false);
 expect(landOverlayBaseOrphanedV1(base,never)).toBe(true);
});

test("the overlay build leaves the record beside its overlays, and the land-overlays writer removes the bases of vanished checkouts only",async()=>{
 const home=fresh(),root=fresh(),other=fresh(),cache=join(home,".l"),now=Date.now(),long=now-30*24*3600*1000;
 const base=join(cache,"aaaa");
 await landBuildOverlayV1(root,landOverlayRootV1(base,"H1"),{entries:[],bytes:new Map()} as never);
 expect(readLandCheckoutRecordV1(base)!.root).toBe(root);expect(existsSync(landCheckoutRecordPathV1(base))).toBe(true);expect(readdirSync(base)).not.toContain(".checkout");
 const gone=join(cache,"bbbb"),held=join(cache,"cccc"),legacy=join(cache,"dddd"),kept=join(cache,"eeee");
 for(const directory of [gone,held,legacy,kept]){mkdirSync(join(directory,"H9"),{recursive:true});writeFileSync(join(directory,"H9","file"),"overlay");}
 const vanished=fresh();writeLandCheckoutRecordV1(gone,vanished);writeLandCheckoutRecordV1(held,vanished);writeLandCheckoutRecordV1(kept,other);
 rmSync(vanished,{recursive:true});lock(held,"H9",444);
 for(const directory of [gone,held,legacy,kept])utimesSync(join(directory,"H9"),long/1000,long/1000);
 writeFileSync(landCheckoutRecordPathV1(join(cache,"ffff")),JSON.stringify({version:1,root:other,dev:1,ino:1}));
 const writers=(dryRun:boolean)=>realDiskWritersV1({workspace:home,home,tmp:home,uid:501,environment:{},now:()=>now,alive:pid=>pid===444,dryRun}),writer=(dryRun:boolean)=>writers(dryRun).find(item=>item.row.id==="land-overlays")!;
 expect(writer(true).root).toBe(cache);
 await writer(true).collect!({needBytes:1});
 for(const directory of [gone,held,legacy,kept])expect(existsSync(directory),directory).toBe(true);
 await writer(false).collect!({needBytes:1});
 expect(existsSync(gone)).toBe(false);
 for(const directory of [held,legacy,kept,base])expect(existsSync(directory),directory).toBe(true);
 expect(existsSync(landCheckoutRecordPathV1(gone))).toBe(false);expect(existsSync(landCheckoutRecordPathV1(kept))).toBe(true);expect(existsSync(landCheckoutRecordPathV1(join(cache,"ffff")))).toBe(false);
});


test("age and orphan collection preserve separately owned roots",async()=>{
 const home=fresh(),cache=join(home,".l"),now=Date.now(),old=new Date(now-30*24*3600*1000);
 const roots=[{name:"live",snapshot:"s",orphaned:false},{name:"orphan",snapshot:"S",orphaned:true}];
 const db=new Database(":memory:");
 try{
  const owner=db.query<{protected:number},[string]>("select case when lower(?1) = 's' or lower(?1) like 'w-%' then 1 else 0 end as protected");
  const writer=(dryRun:boolean)=>realDiskWritersV1({workspace:home,home,tmp:home,uid:501,environment:{},now:()=>now,alive:never,dryRun}).find(item=>item.row.id==="land-overlays")!;
  for(const {name,snapshot,orphaned} of roots){
   const checkout=fresh(),base=join(cache,name);
   for(const lane of [snapshot,"w-unleased","H1","H2","H3"]){
    const folder=join(base,lane);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"file"),"owner");
    if(lane!=="H2"&&lane!=="H3"){utimesSync(join(folder,"file"),old,old);utimesSync(folder,old,old);}
   }
   writeLandCheckoutRecordV1(base,checkout);
   if(orphaned)rmSync(checkout,{recursive:true});
  }
  expect(await writer(true).collect!({needBytes:1})).toBeGreaterThan(0);
  for(const {name,snapshot} of roots)expect(existsSync(join(cache,name,snapshot,"file"))).toBe(true);
  await writer(false).collect!({needBytes:1});
  for(const {name,snapshot} of roots){
   for(const lane of [snapshot,"w-unleased","H1"])expect(existsSync(join(cache,name,lane,"file")),name+"/"+lane).toBe(Boolean(owner.get(lane)!.protected));
   expect(existsSync(landCheckoutRecordPathV1(join(cache,name)))).toBe(true);
  }
 }finally{db.close();}
});
