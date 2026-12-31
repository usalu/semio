/** 📏 Measures a placed official IFC4 inch source in system WebKit and verifies native export. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import spec from "./IFC4-INCH-MEASUREMENT-CASE.json";

const runner=resolve(import.meta.dirname,"ifc-system-webkit-runner.mjs");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
once("./ifc-system-webkit-quantity-probe.js","./ifc4-inch-measurement-webkit-probe.js");
const original=source.indexOf('const fixture = await readFile(resolve(',source.indexOf('if (mode === "quantity")'));
const endOfFixture=source.indexOf('  files.set("proof-quantity.ifc"',original);
assert.ok(original>0&&endOfFixture>original);
source=source.slice(0,original)+`const fixture=await readFile(resolve(${JSON.stringify(spec.fixture)}));
  assert.equal(sha(fixture),${JSON.stringify(spec.sha256)});
`+source.slice(endOfFixture);
const start=source.indexOf("  child = spawn("),end=source.indexOf("    application.href",start);
assert.ok(start>0&&end>start);
source=source.slice(0,start)+"  child = spawn(resolve(host), [\n"+source.slice(end);
once('  let admissionTail = ','  timeout = setTimeout(cancel, 60000);\n  let admissionTail = ');
const result=source.indexOf('    const area = Buffer.from('),last=source.indexOf('  } else if (mode === "real" || mode === "positive")',result);
assert.ok(result>0&&last>result);
source=source.slice(0,result)+`    assert.match(receipt.engine,/AppleWebKit/);
    assert.ok(receipt.english.includes(${JSON.stringify(spec.localized.en)}),receipt.english);
    assert.ok(receipt.german.includes(${JSON.stringify(spec.localized.de)}),receipt.german);
    assert.deepEqual(Buffer.from(receipt.ifc),original);
    assert.equal(receipt.nativeDownload,true);
    assert.deepEqual(await readFile(nativeOutput),original);
    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))),expected);
    const proof=JSON.stringify({manifest:expected,engine:receipt.engine,selected:71,english:receipt.english,german:receipt.german,fileSha256:sha(original),nativeDownload:true});
    await writeFile(resolve(output),proof+"\\n",{flag:"wx"});
    console.log(proof);
`+source.slice(last);
plugin({name:"inch-measurement-webkit",setup(builder){
  builder.onLoad({filter:/ifc-system-webkit-runner[.]mjs$/u},()=>({contents:source,loader:"js",resolveDir:dirname(runner)}));
}});
process.argv.push("quantity");
await import(pathToFileURL(runner).href);
