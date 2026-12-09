import {readFileSync} from "node:fs";
import {redirectCapturedBuiltinReadsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts";
const targets=new Map([["node:fs","./a"],["fs","./a"],["node:fs/promises","./b"],["fs/promises","./b"],["node:module","./c"],["module","./c"]]);
const js=new Bun.Transpiler({loader:"js",target:"bun"});
const raw=process.argv[2]==="-"?await Bun.stdin.text():readFileSync(process.argv[2]!,"utf8");
const source=new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(raw);
console.log(js.scan(source).imports.map(i=>i.path).join(","));
try{redirectCapturedBuiltinReadsV1(source,false,js,targets,(code)=>Object.assign(new Error(code),{code}),"x");console.log("OK");}catch(e){console.log("REFUSED",(e as Error).message);}
