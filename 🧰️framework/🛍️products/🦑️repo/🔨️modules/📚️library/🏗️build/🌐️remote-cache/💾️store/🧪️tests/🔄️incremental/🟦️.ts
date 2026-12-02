import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {remoteCacheMetaPathV1} from "../../../🏷️retention/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {actionResultOfV1,bodyV1,sha256V1} from "../🧰️entries.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const open=async(extra:Readonly<{fullScanMilliseconds?:number}>)=>{
 const path=mkdtempSync(join(tmpdir(),"rcache-incremental-"));scratch.push(path);
 return RemoteCacheStoreV1.open({directory:path,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,...extra});
};

const publish=async(store:RemoteCacheStoreV1,name:string)=>{
 const blob=new TextEncoder().encode(`${name}-`.repeat(40)),hash=sha256V1(blob),result=actionResultOfV1([blob]),key=sha256V1(new TextEncoder().encode("ac-"+name));
 await store.put("main","cas",hash,bodyV1(blob),{mode:"content",verify:true,declaredLength:blob.length});
 await store.put("main","ac",key,bodyV1(result),{mode:"replace",declaredLength:result.length,slot:{slot:key,refs:[hash]}});
 return `main/ac/${key.slice(0,2)}/${key}`;
};

const disturb=async(store:RemoteCacheStoreV1,behindTheBack:boolean)=>{
 const kept=await publish(store,"kept"),gone=await publish(store,"gone"),root=store.root;
 writeFileSync(remoteCacheMetaPathV1(root,kept),"not json");
 if(behindTheBack){
  unlinkSync(join(root,...gone.split("/")));
  const added=`main/nx/aa/${"a".repeat(30)}`;mkdirSync(dirname(join(root,...added.split("/"))),{recursive:true});writeFileSync(join(root,...added.split("/")),"hello");
 }
 await Bun.sleep(5);
 return {kept,gone};
};

test("a refresh after the first scan lists the names: an entry another process removed is forgotten, one it wrote is learnt, and the rows held in memory are not read from disk again",async()=>{
 const store=await open({}),before=store.usage();
 const {gone}=await disturb(store,true);
 expect(store.usage().entries).toBe(before.entries+4);
 await store.refresh();
 const after=store.usage();
 expect(await store.read("main","ac",gone.split("/")[3]!)).toBeUndefined();
 expect(await store.read("main","nx","a".repeat(30))).toBeDefined();
 expect(after.entries).toBe(before.entries+4);
 expect(after.slotted,"the sidecar of the removed entry is gone, the unreadable sidecar of the held entry is not read again").toBe(1);
 await store.close();
});

test("a full scan reads every file again, so what changed behind the back of the process is seen: with a full scan on every refresh the unreadable sidecar of a held entry is dropped",async()=>{
 const store=await open({fullScanMilliseconds:0});
 await disturb(store,false);
 expect(store.usage().slotted).toBe(2);
 await store.refresh();
 expect(store.usage().slotted).toBe(1);
 await store.close();
});

test("entries put while the store runs are never lost by a refresh, and the bytes follow the rows",async()=>{
 const store=await open({});
 const first=await publish(store,"one");await store.refresh();const second=await publish(store,"two");await store.refresh();
 const usage=store.usage();
 expect(usage.entries).toBe(4);
 expect(usage.slotted).toBe(2);
 expect(await store.read("main","ac",first.split("/")[3]!)).toBeDefined();
 expect(await store.read("main","ac",second.split("/")[3]!)).toBeDefined();
 await store.close();
});
