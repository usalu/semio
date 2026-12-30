/** 🚪️ An ordinary test process is confined by the preload, its children too, and a child that loads the preload again stays silent. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {confineProcessV1,kernelRefusesV1} from "../../🟦️.ts";

test.skipIf(process.platform!=="darwin")("the kernel refuses the service manager to this process and to its children, and says nothing in them",async()=>{
 expect(kernelRefusesV1()).toBe(true);
 expect(await confineProcessV1()).toBeUndefined();
 const child=spawnSync(process.execPath,["-e",`const {guardServicesByKernelV1,kernelRefusesV1}=await import(${JSON.stringify(join(import.meta.dir,"../../🟦️.ts"))});console.log(await guardServicesByKernelV1(),kernelRefusesV1());`],{encoding:"utf8"});
 expect([child.stdout.trim(),child.stderr]).toEqual(["confined true",""]);
 expect(spawnSync("ps",["-p","1"]).status).toBe(0);
},30000);
