import {resolve} from "node:path";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/";
const child=Bun.spawn([process.execPath,"test",resolve(base+"🧾️funding/🧪️tests/🟦️.test.ts"),resolve(base+"🧪️tests/♻️phase/🟦️.ts")],{stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;
