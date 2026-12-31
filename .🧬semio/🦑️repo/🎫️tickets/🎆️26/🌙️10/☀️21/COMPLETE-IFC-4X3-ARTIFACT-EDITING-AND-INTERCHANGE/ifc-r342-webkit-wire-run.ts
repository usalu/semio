/** 🍎 Runs exact AdvancedBrep wire acceptance through the established native WebKit download host. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const here=import.meta.dirname;
const fixture=resolve(root,"🧪️fixtures/official/cube-advanced-brep.ifc");
const hash=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
const runner=resolve(here,"ifc-system-webkit-runner.mjs");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
once("./ifc-system-webkit-quantity-probe.js","./ifc-r342-webkit-wire-probe.js");
once('resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc")',JSON.stringify(fixture));
once("c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885",hash(readFileSync(fixture)));
const spawnStart=source.indexOf("  child = spawn("),spawnEnd=source.indexOf("    application.href",spawnStart);
assert.ok(spawnStart>0&&spawnEnd>spawnStart);
source=source.slice(0,spawnStart)+"  child = spawn(resolve(host), [\n"+source.slice(spawnEnd);
once("  let admissionTail = ","  timeout = setTimeout(cancel, 60000);\n  let admissionTail = ");
const resultStart=source.indexOf('    const area = Buffer.from('),resultEnd=source.indexOf('  } else if (mode === "real" || mode === "positive")',resultStart);
assert.ok(resultStart>0&&resultEnd>resultStart);
source=source.slice(0,resultStart)+`
    assert.equal(receipt.exactPreviewOnly,true);
    assert.ok(receipt.painted>receipt.previousCyan+20);
    assert.match(receipt.status,/#49, #61, #57, #53/u);
    assert.match(receipt.status,/Trimmung und Körper nicht geprüft/u);
    assert.equal(receipt.ifc,original.toString());
    assert.equal(receipt.nativeDownload,true);
    assert.deepEqual(await readFile(nativeOutput),original);
    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))),expected);
    const proof=JSON.stringify({manifest:expected,engine:receipt.engine,selected:181,painted:receipt.painted,
      cancelled:true,selectionCleared:true,nativeSha256:sha(original),nativeDownload:true});
    await writeFile(resolve(output),proof+"\\n",{flag:"wx"});
    console.log(proof);
`+source.slice(resultEnd);
plugin({name:"ifc-webkit-wire",setup(builder){
  builder.onLoad({filter:/ifc-system-webkit-runner[.]mjs$/u},()=>({contents:source,loader:"js",resolveDir:dirname(runner)}));
}});
process.argv.push("quantity");
await import(pathToFileURL(runner).href);
