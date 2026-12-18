import {resolve} from "node:path";
const test=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🕓️walk/🧪️tests/edge-cadence.test.ts");
const child=Bun.spawn([process.execPath,"test",test],{stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;
