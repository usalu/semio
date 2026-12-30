import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {parse} from "@babel/parser";

test("readiness module has valid TypeScript bindings",()=>{
 const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts";
 expect(()=>parse(readFileSync(path,"utf8"),{sourceType:"module",plugins:["typescript"]})).not.toThrow();
});
