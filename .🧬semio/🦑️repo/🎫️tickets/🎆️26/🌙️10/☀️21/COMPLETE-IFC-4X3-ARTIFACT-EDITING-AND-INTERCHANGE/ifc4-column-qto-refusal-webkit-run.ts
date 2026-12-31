/** 🍎 Verifies exact native export with an authentic IFC4 column whose dependent metadata is ambiguous. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {fixture} from "./ifc4-depth-proof.ts";

const directory=import.meta.dirname;
const runName="./🗑️generated/ifc-column-qto-read-only-wk.js";
function only(text:string,before:string,after:string):string{
  assert.equal(text.split(before).length,2,before);
  return text.replace(before,()=>after);
}
let probe=readFileSync(resolve(directory,"ifc-r338-webkit-wall-probe.js"),"utf8");
const first=probe.indexOf("    const before="),last=probe.indexOf('    mark("language");',first);
assert.ok(first>=0&&last>first);
probe=probe.slice(0,first)+"    const original=await hash(source);\n"+probe.slice(last);
probe=only(probe,"wellness.ifc","psets-read-only.ifc").replaceAll("270549","512");
probe=only(probe,"Extrusionstiefe: 450. mm","Extrusionstiefe: 3. m");
const start=probe.indexOf('    mark("edit");'),end=probe.indexOf("  } catch (error)",start);
assert.ok(start>=0&&end>start);
probe=probe.slice(0,start)+"    mark(\"edit\");\n    const input=await control(\"ifc-column-depth\");\n    select(input,\"4,\",\"input\");\n    const note=byId(\"ifc-column-unit-note\");\n    if(!byId(\"ifc-column-depth-apply\").disabled||note.hidden||!note.textContent.includes(\"keine sichere Änderung\")||!byId(\"undo\").disabled)\n      throw Error(\"The unproved column still offers a write\");\n    mark(\"export\");\n    const blob=await exact(original,true);\n    report({ok:true,engine:navigator.userAgent,unsupportedWritesRefused:true,ifc:await blob.text()});\n"+probe.slice(end);
await Bun.write(resolve(directory,runName),probe);

const runner=resolve(directory,"ifc-system-webkit-runner.mjs");
let source=readFileSync(runner,"utf8");
const once=(before:string,after:string)=>{source=only(source,before,after);};
once("./ifc-system-webkit-quantity-probe.js",runName);
once('resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc")',JSON.stringify(fixture));
once("c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885",createHash("sha256").update(readFileSync(fixture)).digest("hex"));
const spawnStart=source.indexOf("  child = spawn("),spawnEnd=source.indexOf("    application.href",spawnStart);
assert.ok(spawnStart>=0&&spawnEnd>spawnStart);
source=source.slice(0,spawnStart)+"  child = spawn(resolve(host), [\n"+source.slice(spawnEnd);
once("  let admissionTail = ","  timeout = setTimeout(cancel, 60000);\n  let admissionTail = ");
const resultStart=source.indexOf('    const area = Buffer.from('),resultEnd=source.indexOf('  } else if (mode === "real" || mode === "positive")',resultStart);
assert.ok(resultStart>=0&&resultEnd>resultStart);
source=source.slice(0,resultStart)+"    assert.equal(receipt.unsupportedWritesRefused,true);\n    assert.equal(receipt.nativeDownload,true);\n    assert.equal(receipt.ifc,original.toString());\n    assert.deepEqual(await readFile(nativeOutput),original);\n    assert.equal(sha(await readFile(join(root,\".ifc-poc.json\"))),expected);\n    const proof=JSON.stringify({manifest:expected,engine:receipt.engine,selected:512,\n      depthReadable:true,writeRefused:true,nativeSha256:sha(original),nativeDownload:true});\n    await writeFile(resolve(output),proof+\"\\n\",{flag:\"wx\"});\n    console.log(proof);\n"+source.slice(resultEnd);
plugin({name:"column-read-only-webkit",setup(builder){
  builder.onLoad({filter:/ifc-system-webkit-runner[.]mjs$/u},()=>({contents:source,loader:"js",resolveDir:dirname(runner)}));
}});
process.argv.push("quantity");
await import(pathToFileURL(runner).href);
