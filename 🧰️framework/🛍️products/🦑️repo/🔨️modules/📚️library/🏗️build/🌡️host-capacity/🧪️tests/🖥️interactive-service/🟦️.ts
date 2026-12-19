import {expect,test} from "bun:test";
import {mkdtempSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {chargedHostMegabytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
import {readHostWardenGrantsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../🎛️control/🟦️.ts";

test("interactive service owns an explicit retained interactive grant for its lifetime",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"service-grant-"));
 const host={version:1 as const,atMs:Date.now(),platform:"darwin" as const,cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
 let seen:ReturnType<typeof readHostWardenGrantsV1>=[];
 const context={onChildStart:()=>{seen=readHostWardenGrantsV1(join(directory,"warden"));},directory,environment:{LANG:"en_US.UTF-8"},write:()=>{},policy:BUILD_HOST_CAPACITY_POLICY_V1,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0})};
 const probe=`const fs=require('node:fs'),path=require('node:path');const g=JSON.parse(fs.readFileSync(path.join(process.argv[1],'grants',process.env.SEMIO_HOST_CAPACITY_GRANT+'.json'),'utf8'));process.exit(g.operation==='interactive-service'&&g.priority==='interactive'&&g.retainReservation===true&&g.reservedMegabytes===100&&g.startMs>0?0:3);`;
 try{await expect(runCapacityCommandV1(["run","--operation=interactive-service","--","true"],context)).rejects.toThrow("interactive-service-requires-memory");expect(await runCapacityCommandV1(["run","--operation=interactive-service","--memory=100","--",process.execPath,"-e",probe,directory],context)).toBe(0);expect(seen).toHaveLength(1);expect(seen[0]).toMatchObject({interactiveService:true,serviceMegabytes:100});expect(readdirSync(join(directory,"grants"))).toEqual([]);}finally{rmSync(directory,{recursive:true,force:true});}
});

test("service reservation stays fully charged after ordinary reservations settle",()=>{
 const policy={...BUILD_HOST_CAPACITY_POLICY_V1,memory:{...BUILD_HOST_CAPACITY_POLICY_V1.memory,settledAfterMilliseconds:1,retainedKeepMegabytes:0,retainedKeepBasisPoints:10000}};
 const grant={operation:"command",reservedMegabytes:1000,observedMegabytes:100,admittedAtMs:1,retainReservation:true};
 expect(chargedHostMegabytesV1(policy,grant,100)).toBe(100);
 expect(chargedHostMegabytesV1(policy,{...grant,operation:"interactive-service"},100)).toBe(1000);
});
