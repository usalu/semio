import assert from "node:assert/strict";
import { createHash } from "node:crypto";

const address=process.argv[2]??"http://127.0.0.1:6184";
const url=new URL("/🔌️plugin-modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/cli.js",address);
assert(["127.0.0.1","localhost"].includes(url.hostname),"only a local preview is allowed");
const response=await fetch(url);assert(response.ok);const source=await response.text();
const first=source.indexOf("function consoleStream(writeLine) {"),last=source.indexOf("\nconst stdoutStream =",first);
assert(first>=0&&last>first,"served stream adapter anchors changed");
const adapter=Function(source.slice(first,last)+"; return consoleStream;")();
const lines:string[]=[],stream=adapter((line:string)=>lines.push(line)),encode=new TextEncoder();
for(const piece of ["[TRACE] WAND_","STAGE_V2 outcome=", "completed calls=[1, 2]", " micros=[3, 4] missing_clock=0", "\n"]) {stream.write(encode.encode(piece));stream.blockingFlush();}
assert.deepEqual(lines,["[TRACE] WAND_STAGE_V2 outcome=completed calls=[1, 2] micros=[3, 4] missing_clock=0"]);
for(const piece of ["WAND_STAGE_","V2 outcome=completed\n"]) {stream.write(encode.encode(piece));stream.blockingFlush();}
assert.equal(lines[1],"WAND_STAGE_V2 outcome=completed");
const fragment=source.slice(last,source.indexOf("export const stdin",last));
assert(fragment.includes("text.startsWith(\"[TRACE]\")")&&fragment.includes("console.debug(line)")&&fragment.includes("console.error(line)"),"served stderr classifier changed");
console.log(JSON.stringify({url:url.href,sha256:createHash("sha256").update(source).digest("hex"),lines,classification:{prefixed:"debug by served predicate",unprefixed:"error by served predicate"},browserConsoleDelivery:"not-tested"}));
