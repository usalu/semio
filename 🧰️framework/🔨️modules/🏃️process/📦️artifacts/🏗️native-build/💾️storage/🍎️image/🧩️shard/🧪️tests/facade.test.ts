import{expect,test}from"bun:test";
import{resolve}from"node:path";

test("the public shard facade and disk watermark load the canonical owner",async()=>{
 const shard=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts"));
 const watermark=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts"));
 expect(typeof shard.reclaimNativeImageShardsV1).toBe("function");expect(typeof watermark.createRealDiskWatermarkV1).toBe("function");
});
