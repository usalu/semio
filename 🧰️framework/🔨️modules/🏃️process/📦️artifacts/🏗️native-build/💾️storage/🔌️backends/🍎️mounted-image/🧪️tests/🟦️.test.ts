import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./🔣️.json" with {type:"json"};
import {mountedImageStorageOperationsV1} from "../🟦️.ts";
import {nativeImageInventoryHasAssociationV1} from "../📐️geometry/🟦️.ts";
import associations from "./association.json";

test("kernel associations include attached images without mounts",()=>{
 using db=new Database(":memory:");for(const row of associations){const oracle=db.query("select exists(select 1 from json_each(?1,'$.images') i where json_extract(i.value,'$.image-path')=?2 or exists(select 1 from json_each(i.value,'$.system-entities') e where json_extract(e.value,'$.mount-point')=?3)) as found").get(JSON.stringify(row),"/x/fixed.dmg","/x/m") as {found:number};expect(Boolean(oracle.found),row.name).toBe(row.expected);expect(nativeImageInventoryHasAssociationV1({images:row.images},"/x/fixed.dmg","/x/m"),row.name).toBe(row.expected);}expect(()=>nativeImageInventoryHasAssociationV1({},"/x/fixed.dmg","/x/m")).toThrow();
});

test("the recovered-child owner is wired and refuses a foreign parent without handing out a child",async()=>{
 const owner=await import("../../../🧹️cleanup/🎛️command/🟦️.ts"),available=typeof (owner as Record<string,unknown>)["withPersistentNativeRecoveredMountedChildV1"]==="function",db=new Database(":memory:");
 try{for(const row of rows){const oracle=db.query("select ?1 = 1 as accepted").get(Number(available)) as {accepted:number};expect(available,row.name).toBe(row.available);expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);expect(mountedImageStorageOperationsV1.withRecoveredMountedChild,row.name).toBe((owner as Record<string,unknown>)["withPersistentNativeRecoveredMountedChildV1"]);let handed=false;const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined};await expect(Promise.resolve().then(()=>mountedImageStorageOperationsV1.withRecoveredMountedChild!({} as never,{control} as never,async()=>{handed=true;}))).rejects.toThrow();expect(handed).toBe(false);}}finally{db.close();}
});
