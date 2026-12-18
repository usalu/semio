import {resolve} from "node:path";
const root=resolve(import.meta.dir,"../../../../../../.."),file=resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🧪️tests/🟦️.ts");
const child=Bun.spawn([process.execPath,"test","--max-concurrency=1",file,resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🧪️tests/retirement-route.test.ts")],{cwd:root,stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;
