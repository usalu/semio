import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import fixture from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛠️native-toolchain/🧫️fixtures/🔣️.json" with{type:"json"};
import boundary from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛠️native-toolchain/🧫️fixtures/🪢️boundary.json" with{type:"json"};
import{withRepositoryNativeToolchainV1,withNativeToolchainBoundaryV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛠️native-toolchain/🟦️.ts";
import{privateRepositoryWorkspaceV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H163/proof3/f25.ts";
const repository=await privateRepositoryWorkspaceV1();

test("a fabricated caller cannot issue a native toolchain scope",async()=>{
 const db=new Database(":memory:");let called=false;try{const oracle=db.query("select 0 accepted").get() as{accepted:number};expect(Boolean(oracle.accepted)).toBe(fixture.cases[0]!.accepted);await expect(Promise.resolve().then(()=>withRepositoryNativeToolchainV1(repository.root,{} as never,{} as never,{},async()=>{called=true;}))).rejects.toThrow();expect(called).toBe(false);}finally{db.close();}
});

test("Rust boundary checks bracket both success and failure",async()=>{
 const db=new Database(":memory:");try{for(const row of boundary.cases){const trace:string[]=[];let checks=0,failed=false,aggregate=false;try{await withNativeToolchainBoundaryV1(async()=>{trace.push(++checks===1?"rust-before":"rust-after");if(checks===2&&row.afterFails)throw Error("recheck failed");},async()=>{trace.push("body");if(row.bodyFails)throw Error("body cancelled");});}catch(error){failed=true;aggregate=error instanceof AggregateError;}const oracle=db.query("select 'rust-before,body,rust-after' trace, (?1 or ?2) failed, (?1 and ?2) aggregate").get(row.bodyFails,row.afterFails) as{trace:string;failed:number;aggregate:number};expect(trace.join(",")).toBe(oracle.trace);expect(trace).toEqual(row.trace);expect(failed).toBe(row.fails);expect(failed).toBe(Boolean(oracle.failed));expect(aggregate).toBe(row.aggregate);expect(aggregate).toBe(Boolean(oracle.aggregate));}}finally{db.close();}
});
