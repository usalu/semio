/** 🍎 Verifies exact native IFC4 wall quantities through the system WebKit host. */
import assert from "node:assert/strict";
import {readFileSync, writeFileSync} from "node:fs";
import {dirname, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import specification from "./IFC4-RAIL-DEPTH-CASE.json";

const here = import.meta.dirname;
const mode = process.env.IFC_RAIL_WK_CASE ?? "standard";
assert.match(mode,/^(standard|shorthand|exponent)$/u);
const selected = mode==="shorthand"||mode==="exponent" ? specification.alternateDepths[mode]
  : {input:"3,5",depth:"3.5",side:"28.0",volume:"8.4"};
const values = [selected.depth,selected.depth,selected.side,selected.side,selected.volume,selected.volume];
const changes = specification.changes.map((change,index) => ({...change,after:values[index]}));
const replace = (source:string,before:string,after:string) => {
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,() => after);
};
const verify = `const edits = ${JSON.stringify(changes)};
function expectedWallDepth(text) {
  return edits.reduce((result,edit) => {
    const lines = result.split("\\n");
    const prefix = "#" + edit.id + "=" + edit.type + "(";
    const matches = lines.map((row,index) => row.startsWith(prefix) ? index : -1).filter(index => index >= 0);
    if (matches.length !== 1) throw Error("Unexpected native record " + edit.id);
    const index = matches[0], row = lines[index];
    const args = row.slice(prefix.length,row.lastIndexOf(");")).split(",");
    if (args[edit.argumentIndex] !== edit.before) throw Error("Unexpected authored value " + edit.id);
    args[edit.argumentIndex] = edit.after;
    lines[index] = prefix + args.join(",") + row.slice(row.lastIndexOf(");"));
    return lines.join("\\n");
  },text);
}`;
assert.match(process.argv[3] ?? "",/^[0-9a-f]{64}$/u);
const variant = process.argv[3].slice(0,12);
const probeName = "./🗑️generated/r339-wk-"+variant+"-"+mode+".js";
let probe = readFileSync(resolve(here,"ifc-r338-webkit-wall-probe.js"),"utf8");
const start = probe.indexOf('    const before="#270541'),end = probe.indexOf("    const [original,edited]",start);
assert.ok(start>0&&end>start);
probe = probe.slice(0,start)+verify+"\n    const editedText=expectedWallDepth(text);\n"+probe.slice(end);
probe = probe.replaceAll("270549","219");
probe = replace(probe,'"wellness.ifc"','"rail-wall.ifc"');
probe = replace(probe,"Extrusionstiefe: 450. mm","Extrusionstiefe: 2.8 m");
probe = replace(probe,"Extrusionstiefe (mm)","Extrusionstiefe (m)");
probe = replace(probe,'select(input,"600,5","input");','select(input,'+JSON.stringify(selected.input)+',"input");');
probe = replace(probe,'    await exact(edited);\n    await control("download-preview");',`
    await exact(edited);
    (await control("inspect-properties")).click();
    const props = await control("property-selector");
    for (const [id,expected] of [[627,${Number(selected.depth)}],[629,${Number(selected.side)}],[631,${Number(selected.volume)}]]) {
      const key = "o:634:633:"+id;
      await wait(() => Array.from(props.options).some(option => option.value === key));
      select(props,key);
      const value = await control("property-value");
      if (!value.readOnly || Number(value.value.replace(",",".")) !== expected) throw Error("Incorrect derived quantity "+id);
    }
    await control("download-preview");`);
writeFileSync(resolve(here,probeName),probe);

const runner = resolve(here,"ifc-system-webkit-runner.mjs");
let source = readFileSync(runner,"utf8");
source = replace(source,"./ifc-system-webkit-quantity-probe.js",probeName);
const initial='resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc")';
source = replace(source,initial,JSON.stringify(resolve(specification.fixture)));
source = replace(source,"c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885",
  "de6799dc91d9618672dcfddf3e6b005bf7bf39ad50f18b5f8123b562fd0de935");
const spawnStart = source.indexOf("  child = spawn("),spawnEnd = source.indexOf("    application.href",spawnStart);
assert.ok(spawnStart>0&&spawnEnd>spawnStart);
source=source.slice(0,spawnStart)+"  child = spawn(resolve(host), [\n"+source.slice(spawnEnd);
source=replace(source,"  let admissionTail = ","  timeout = setTimeout(cancel, 120000);\n  let admissionTail = ");
const resultStart=source.indexOf('    const area = Buffer.from('),resultEnd=source.indexOf('  } else if (mode === "real" || mode === "positive")',resultStart);
assert.ok(resultStart>0&&resultEnd>resultStart);
source=source.slice(0,resultStart)+`
    ${verify}
    const edited = Buffer.from(expectedWallDepth(original.toString()));
    assert.notDeepEqual(edited,original);
    assert.deepEqual(receipt.history,[edited,original,edited,edited].map(sha));
    assert.equal(receipt.ifc,edited.toString());
    assert.equal(receipt.rasterChanged,true);
    assert.equal(receipt.nativeDownload,true);
    assert.deepEqual(await readFile(nativeOutput),edited);
    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))),expected);
    await writeFile(resolve(output),edited,{flag:"wx"});
    console.log(JSON.stringify({manifest:expected,engine:receipt.engine,product:219,depth:${Number(selected.depth)},unit:"m",
      quantityChanges:5,exactHistory:true,sha256:sha(edited),nativeDownload:true,rasterChanged:true}));
`+source.slice(resultEnd);
plugin({name:"ifc-webkit-rail-wall",setup(builder) {
  builder.onLoad({filter:/ifc-system-webkit-runner[.]mjs$/u},() => ({contents:source,loader:"js",resolveDir:dirname(runner)}));
}});
process.argv.push("quantity");
await import(pathToFileURL(runner).href);
