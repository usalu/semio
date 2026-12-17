import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./🔣️.json" with {type:"json"};
import {mountedImageStorageOperationsV1} from "../🟦️.ts";

test("missing recovered-child owner refuses without handing out a child",async()=>{
 const owner=await import("../../../🧹️cleanup/🎛️command/🟦️.ts"),available=typeof (owner as Record<string,unknown>)["withPersistentNativeRecoveredMountedChildV1"]==="function",db=new Database(":memory:");
 try{for(const row of rows){const oracle=db.query("select ?1 = 1 as accepted").get(Number(available)) as {accepted:number};expect(available,row.name).toBe(row.available);expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);let handed=false;await expect(mountedImageStorageOperationsV1.withRecoveredMountedChild!({} as never,{} as never,async()=>{handed=true;})).rejects.toMatchObject({key:"native-build.storage.recovered-mounted-child-unavailable"});expect(handed).toBe(false);}}finally{db.close();}
});
