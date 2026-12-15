import {pinnedTestToolsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🟦️.ts";
console.log(process.cwd());
try{console.log(pinnedTestToolsV1(["python"],process.cwd()));}catch(e){console.log(String((e as Error).message));}
