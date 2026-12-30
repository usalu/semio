import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { withStageOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
import { stageCargoV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts";

const root=process.cwd();
const generated=join(import.meta.dirname,"🗑️generated");
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const stage=join(generated,"lz");
assert.equal(digest(await readFile(join(generated,"mq","tree","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts"))),"9a652cde2140db58a78df312b45f67ec5120cdfb829758d2a2472b89927f4ad3");
assert.equal(digest(await readFile(join(stage,"stage.json"))),"415ad0b87ed832259f5fabee7e8760968be9901b74138fbe34689aa5a0676127");
const overlayCode=withStageOverlayV1.toString();
assert.match(overlayCode,/staged\.filter\([\s\S]{0,80}includes\("\/"\)/u);
assert.doesNotMatch(overlayCode,/held\??\.staged[\s\S]{0,30}filter\(/u);
const stop=new AbortController(),interrupt=()=>stop.abort();
process.once("SIGINT",interrupt);
process.once("SIGTERM",interrupt);
try {
  const result=await stageCargoV1({
    root,directory:stage,language:"en",environment:process.env,signal:stop.signal,
    store:"isolated",configuration:"prototype",
    files:["metadata","--format-version","1","--manifest-path","✏️s/Cargo.toml"],
    notice:line=>{if(line.length<=2048)console.log(line);},
  });
  assert.equal(result.status,"passed",result.lines.filter(line=>line.length<=2048).join("\n"));
  assert.equal(digest(await readFile(join(stage,"stage.json"))),"415ad0b87ed832259f5fabee7e8760968be9901b74138fbe34689aa5a0676127");
  console.log("The managed registry resolution passed on the exact staged Jack sources.");
} finally {
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
}
