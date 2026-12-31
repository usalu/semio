/** 🍎 Runs exact millimetre wall history through the system WebKit download host. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";
import {buildRailSiblingFixture} from "./ifc4-rail-large-sibling-fixture.ts";

const here=import.meta.dirname;
const siblings=process.env.IFC_WEBKIT_RAIL_SIBLINGS==="1";
const {before,after}=await (siblings?buildRailSiblingFixture():buildRailMmFixture());
const sourceFile=resolve(here,"🗑️generated/wk-mm-source-"+(siblings?"siblings":"single")+".ifc");
await Bun.write(sourceFile,before);
const hash=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const replace=(text:string,from:string,to:string)=>{
  assert.equal(text.split(from).length,2,from);
  return text.replace(from,()=>to);
};
assert.match(process.argv[3]??"",/^[0-9a-f]{64}$/u);
const variant=process.argv[3].slice(0,12);
const probeName="./🗑️generated/mm-wk-"+variant+(siblings?"-siblings":"")+".js";
let probe=readFileSync(resolve(here,"ifc-r338-webkit-wall-probe.js"),"utf8");
const first=probe.indexOf('    const before="#270541'),last=probe.indexOf("    const [original,edited]",first);
assert.ok(first>0&&last>first);
probe=probe.slice(0,first)+"    const editedText="+JSON.stringify(after)+";\n"+probe.slice(last);
probe=probe.replaceAll("270549","219");
probe=replace(probe,'"wellness.ifc"','"rail-wall-mm.ifc"');
probe=replace(probe,"Extrusionstiefe: 450. mm","Extrusionstiefe: 2800. mm");
probe=replace(probe,'select(input,"600,5","input");','select(input,"3500,","input");');
probe=replace(probe,'    await exact(edited);\n    await control("download-preview");',`
    await exact(edited);
    (await control("inspect-properties")).click();
    const props=await control("property-selector");
    for(const [id,expected,unit] of [[625,8000,"mm"],[626,300,"mm"],[627,3500,"mm"],[628,2.4,"m²"],
      [629,28,"m²"],[630,28,"m²"],[631,8.4,"m³"],[632,8.4,"m³"]]){
      const key="o:634:633:"+id;
      await wait(()=>[...props.options].some(option=>option.value===key));
      select(props,key);
      const value=await control("property-value");
      if(!value.readOnly||Number(value.value.replace(",","."))!==expected||!byId("property-type").textContent.endsWith(": "+unit))
        throw Error("incorrect native quantity "+id);
    }
    await control("download-preview");`);
await Bun.write(resolve(here,probeName),probe);

const runner=resolve(here,"ifc-system-webkit-runner.mjs");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{source=replace(source,from,to);};
once("./ifc-system-webkit-quantity-probe.js",probeName);
once('resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc")',JSON.stringify(sourceFile));
once("c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885",hash(before));
const start=source.indexOf("  child = spawn("),end=source.indexOf("    application.href",start);
assert.ok(start>0&&end>start);
source=source.slice(0,start)+"  child = spawn(resolve(host), [\n"+source.slice(end);
once("  let admissionTail = ","  timeout = setTimeout(cancel, 60000);\n  let admissionTail = ");
const resultStart=source.indexOf('    const area = Buffer.from('),resultEnd=source.indexOf('  } else if (mode === "real" || mode === "positive")',resultStart);
assert.ok(resultStart>0&&resultEnd>resultStart);
source=source.slice(0,resultStart)+`
    const edited=Buffer.from(${JSON.stringify(after)});
    assert.notDeepEqual(edited,original);
    assert.deepEqual(receipt.history,[edited,original,edited,edited].map(sha));
    assert.equal(receipt.ifc,edited.toString());
    assert.equal(receipt.rasterChanged,true);
    assert.equal(receipt.nativeDownload,true);
    assert.deepEqual(await readFile(nativeOutput),edited);
    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))),expected);
    await writeFile(resolve(output),edited,{flag:"wx"});
    console.log(JSON.stringify({manifest:expected,engine:receipt.engine,selected:219,nativeDepth:3500,
      units:["mm","m²","m³"],sourceBytes:original.length,quantityRows:8,exactHistory:true,rasterChanged:true,nativeSha256:sha(edited),nativeDownload:true}));
`+source.slice(resultEnd);
plugin({name:"ifc-webkit-mm",setup(builder){
  builder.onLoad({filter:/ifc-system-webkit-runner[.]mjs$/u},()=>({contents:source,loader:"js",resolveDir:dirname(runner)}));
}});
process.argv.push("quantity");
await import(pathToFileURL(runner).href);
