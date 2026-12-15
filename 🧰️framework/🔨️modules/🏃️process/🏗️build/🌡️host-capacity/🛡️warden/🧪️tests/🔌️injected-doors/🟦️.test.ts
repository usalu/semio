import{expect,test}from"bun:test";
import{createRequire}from"node:module";
import{resolve}from"node:path";
import{HOST_WARDEN_POLICY_V1,unadmittedWardenRootsV1,type HostWardenRowV1,type HostWardenSubjectV1}from"../../🟦️.ts";
import schema from"../../🧬️schema/🔣️.json";

const row=(pid:number,parent:number,command:string):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:300000,stopped:false,elapsedSeconds:600,start:"Sun Nov 29 15:30:00 2026",command});
const child=(pid:number)=>({id:"p"+pid,pid,kind:"bun-eval",rank:53,elapsedSeconds:600,megabytes:300,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,parent:10,admission:512}) as HostWardenSubjectV1;

/** 🔌️ The doors are a port of the warden: a domain-neutral framework knows no product door, so only the patterns it is handed decide which process counts as a light door.
 * @see ../../🧬️schema/🔣️.json */
test("only the injected doors decide which process is a light door",()=>{
 const rows=[row(1,0,"/sbin/launchd"),row(10,1,"/x/fake-door --light query"),row(11,10,"/x/bun -e await Bun.sleep(1)")];
 expect(unadmittedWardenRootsV1(rows,[child(11)],[],[],[]).map(found=>found.pid)).toEqual([11]);
 expect(unadmittedWardenRootsV1(rows,[child(11)],[],[],["fake-door\\s+--light"]).map(found=>found.pid)).toEqual([]);
 expect(unadmittedWardenRootsV1(rows,[child(11)],[],[],["(?:^|\\s)--semio-role=door\\s+repo\\s+leases"]).map(found=>found.pid)).toEqual([11]);
});

test("the memory line of the warden defaults to the authored schema value",()=>{
 expect(HOST_WARDEN_POLICY_V1.memoryLowAvailableBasisPoints).toBe(schema.definitions.Policy.const.memoryLowAvailableBasisPoints);
});

test("the bundle of the warden names no product",async()=>{
 const esbuild=createRequire(import.meta.url)("esbuild"),bundle=await esbuild.build({entryPoints:[resolve(import.meta.dir,"../../🟦️.ts")],bundle:true,write:false,platform:"node",format:"esm",external:["bun:sqlite"]});
 expect(bundle.outputFiles[0].text).not.toContain("🛍️products");
});
