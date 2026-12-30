/** 🍎 Runs the authentic IFC2X3 material edit in the system WebKit host. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";

const file=resolve(import.meta.dirname,"ifc-system-webkit-runner.mjs");
let source=readFileSync(file,"utf8");
const probe="./ifc-system-webkit-quantity-probe.js";
assert.equal(source.split(probe).length,2);
source=source.replace(probe,"./ifc-system-webkit-material-probe.js");
const start=source.indexOf('    const area = Buffer.from('),end=source.indexOf('  } else if (mode === "real" || mode === "positive")',start);
assert.ok(start>0&&end>start);
source=source.slice(0,start)+`    const edited=Buffer.from(original.toString().replace("(#44),#52);","(#44),#217);"));
    assert.notDeepEqual(edited,original);
    assert.deepEqual(receipt.history,[edited,original,edited,edited].map(sha));
    assert.equal(receipt.ifc,edited.toString());
    assert.equal(receipt.rasterUnchanged,true);
    assert.equal(receipt.nativeDownload,true);
    assert.deepEqual(await readFile(nativeOutput),edited);
    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))),expected);
    await writeFile(resolve(output),edited,{flag:"wx"});
    console.log(JSON.stringify({manifest:expected,engine:receipt.engine,product:44,relation:51,material:217,exactHistory:true,sha256:sha(edited),nativeDownload:true,rasterUnchanged:true}));
`+source.slice(end);
plugin({name:"ifc-webkit-material-driver",setup(builder){
  builder.onLoad({filter:/ifc-system-webkit-runner[.]mjs$/u},()=>({contents:source,loader:"js",resolveDir:dirname(file)}));
}});
process.argv.push("quantity");
await import(pathToFileURL(file).href);
