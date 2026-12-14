import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdtempSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

const [stage,sha,out]=process.argv.slice(2);
if (![stage,out].every(value=>/^[a-z][a-z0-9-]*$/.test(value??"")) || !/^[0-9a-f]{64}$/.test(sha??"")) throw Error("expected source stage, its inventory digest, and destination stage");
const generated=join(import.meta.dir,"🗑️generated"), source=join(generated,stage), target=join(generated,out);
if (existsSync(target)) throw Error("destination stage exists");
const digest=(bytes:Buffer|string)=>createHash("sha256").update(bytes).digest("hex");
const inventory=readFileSync(join(source,"inventory.json"));
if (digest(inventory)!==sha) throw Error("source inventory changed");
const entries=new Map<string,[string,string]>(JSON.parse(inventory.toString()).map(([path,live,post]:string[])=>[path,[live,post]]));
const bim="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const ifc=bim+"/🚪️io/📤️export/🏗️ifc/🦀️.rs";
const test=bim+"/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
function pinned(path:string):string {
  const identity=entries.get(path), old=join(source,"tree",path);
  if (!identity || !lstatSync(path).isFile() || !lstatSync(old).isFile()) throw Error("missing preimage: "+path);
  const bytes=readFileSync(old);
  if (digest(readFileSync(path))!==identity[0] || digest(bytes)!==identity[1]) throw Error("changed preimage: "+path);
  return bytes.toString("utf8");
}

const original=pinned(ifc), start=original.indexOf("pub struct OriginalBcfVersion"), end=original.indexOf("fn finish_document",start);
if (start<0 || end<=start) throw Error("BCF production scope changed");
const production=original.slice(start,end);
const work=/!cx\.charge_work_unit\(\) \|\| !cx\.charge_retained_item\((?:size_of::<Self>\(\)|size_of::<bool>\(\)|size_of::<usize>\(\) \+ size_of::<bool>\(\)|copy_size), 0, 0\)\?/g;
const changedWorks=[...production.matchAll(work)].length;
if (changedWorks!==26) throw Error("unexpected scalar charge count: "+changedWorks);
const fixed=production.replace(work,"!cx.charge_work_unit()")
  .replaceAll("text: &str, copy_size: usize, cx:", "text: &str, cx:")
  .replaceAll("self.bytes.prepare(text, size_of::<Self>(), cx)","self.bytes.prepare(text, cx)")
  .replaceAll("self.bytes.commit(text, size_of::<Self>(), cx)","self.bytes.commit(text, cx)");
if (fixed.includes("copy_size")) throw Error("date interface changed");

const oldTest=pinned(test), marker="async fn issued_bcf_house_fields_preserve_source_and_transaction()";
const testStart=oldTest.indexOf(marker);
if (testStart<0) throw Error("BCF regression missing");
const nextTest=oldTest.indexOf("#[semio_framework_async_macros::async_test]",testStart+marker.length);
const testEnd=nextTest<0?oldTest.length:nextTest;
const was=oldTest.slice(testStart,testEnd);
const noCopy="RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, ..CLOSE_GRANT }";
let checks=0;
const deniedStep=/assert!\((!?)caller\.turn\(denied, \|cx\| Ok\(([a-z_]+\.as_mut\(\)\.unwrap\(\)\.(?:prepare|commit)\([^);\n]*?, cx\))\)\)\.unwrap\(\)\.unwrap\(\)(\.is_none\(\))?\);/g;
let next=was.replaceAll("RetainedCloneGrant { maximum_items: 0, ..CLOSE_GRANT }",noCopy)
  .replace(deniedStep,(_matched,negated:string,operation:string,none:string|undefined)=>{
    checks++;
    return operation.startsWith("header.") ?
      `if prefix.is_empty() { assert!(${negated}caller.turn(denied, |cx| { let fuel=cx.fuel_remaining(); cx.consume_fuel(fuel); Ok(${operation}) }).unwrap().unwrap()${none??""}); }` : "";
  });
if (checks!==12) throw Error("unexpected regression denials: "+checks);
const workTurn=/caller\.turn\(CLOSE_GRANT, \|cx\| Ok\(([a-z_]+\.as_mut\(\)\.unwrap\(\)\.(?:prepare|commit)\([^);\n]*?, cx\))\)\)/g;
next=next.replace(workTurn,"caller.turn(denied, |cx| Ok($1))");

const bodies=[
  [ifc,original.slice(0,start)+fixed+original.slice(end)],
  [test,oldTest.slice(0,testStart)+next+oldTest.slice(testEnd)],
];
const pending=mkdtempSync(join(generated,"bcfwork.pending-"));
const rows=[];
for (const [path,body] of bodies) {
  const to=join(pending,"tree",path);
  mkdirSync(dirname(to),{recursive:true});
  writeFileSync(to,body,{flag:"wx"});
  rows.push([path,...entries.get(path)!,digest(body)]);
}
const updates=JSON.stringify(rows,null,2)+"\n";
writeFileSync(join(pending,"updates.json"),updates,{flag:"wx"});
renameSync(pending,target);
console.log(JSON.stringify({paths:rows.length,scalarTransitions:changedWorks,regressionDenials:checks,updatesSha256:digest(updates)}));
