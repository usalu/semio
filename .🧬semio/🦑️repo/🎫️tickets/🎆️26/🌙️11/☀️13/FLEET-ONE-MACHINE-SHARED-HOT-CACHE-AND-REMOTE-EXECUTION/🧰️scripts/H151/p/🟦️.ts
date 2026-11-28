import{expect,test}from"bun:test";
import{cpus,totalmem,freemem,hostname,loadavg}from"node:os";
import{existsSync}from"node:fs";
import{testCheckoutRootV1}from"../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🟦️.ts";
test("probe",()=>{
 const root=testCheckoutRootV1();
 console.log("[DEBUG] probe",JSON.stringify({host:hostname(),cores:cpus().length,totalGB:Math.round(totalmem()/2**30),freeGB:Math.round(freemem()/2**30),load:loadavg(),root,owners:existsSync(root+"/📋️build-owners.json"),cwd:process.cwd(),dir:import.meta.dir,jsc:typeof process.getBuiltinModule?.("bun:jsc")?.heapStats,env:Object.keys(process.env).filter(k=>k.startsWith("SEMIO")).sort()}));
 expect(1).toBe(1);
});
