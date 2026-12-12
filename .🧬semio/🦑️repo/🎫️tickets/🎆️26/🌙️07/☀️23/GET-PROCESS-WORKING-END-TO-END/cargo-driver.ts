import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
const mod=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔒️lease/🧪️tests/🟦️.ts");
await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"cargo-driver",maximumElapsedMilliseconds:0},{},Date.now()),async()=>{await mod.proveCargoBuildLeasesV1(process.argv[2]!);});console.log("CARGO-OK");
