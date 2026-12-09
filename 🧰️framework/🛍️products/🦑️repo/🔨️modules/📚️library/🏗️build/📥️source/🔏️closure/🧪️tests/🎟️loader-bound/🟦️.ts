import{test,expect}from"bun:test";
import{buildSourceClosureStdinLoaderV1}from"../../🟦️.ts";
import{buildSourceClosureNodeStdinLoaderV1}from"../../🟢️node/🟨️.mjs";
import closure from"../../🧬️schema/🔣️.json";
import entry from"../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json";

/** 🎟️ The captured runtime entry admits every loader the closure may emit, so a growing loader names this test instead of failing every graph service start. */
test("entry command admits the closure loader bound",()=>{
 const bound=closure.definitions.Policy.const.maximumLoaderBytes,admitted=entry.definitions.Policy.const.maximumLoaderBytes;
 expect({policy:admitted>=bound,argument:entry.definitions.Command.properties.arguments.items.maxLength>=bound}).toEqual({policy:true,argument:true});
});

/** 📏️ Each emitted loader keeps a quarter of the shared bound as headroom. */
for(const[runtime,loader]of[["bun",buildSourceClosureStdinLoaderV1],["node",buildSourceClosureNodeStdinLoaderV1(closure.definitions.Policy.const)]]as const)test(runtime+" loader keeps headroom below the bound",()=>{
 const bytes=Buffer.byteLength(loader),bound=Math.min(closure.definitions.Policy.const.maximumLoaderBytes,entry.definitions.Policy.const.maximumLoaderBytes);
 expect({runtime,bytes,fits:bytes*4<=bound*3}).toEqual({runtime,bytes,fits:true});
});
