import {resolve} from "node:path";
const test=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/task-log.test.ts");
const child=Bun.spawn([process.execPath,"test","--max-concurrency=1",test],{stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;
