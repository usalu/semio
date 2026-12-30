import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const require=createRequire(resolve("build.mjs"));
const Decimal=require("decimal.js");
const load=path=>import(pathToFileURL(resolve(path)));
const {totals,validate}=await load("model.ts");
const {decode,encode}=await load("exchange.ts");
const read=path=>JSON.parse(readFileSync(path,"utf8"));
const {steps,expected}=read("🧪️tests/native-authoring.json");
const bytes=readFileSync(new URL("./🗑️generated/authored.tendering",import.meta.url));
const [doc]=await decode(bytes,"authored.tendering");
assert.deepEqual(validate(JSON.parse(bytes)),doc);
const {rows,net,vat,gross,...project}=expected;
for(const key of Object.keys(project))assert.equal(doc[key],project[key]);
assert.deepEqual(doc.items.map(({id,...position})=>position),rows);
const amounts=totals(doc);
const base=doc.items.reduce((sum,row)=>sum.add(new Decimal(row.quantity).times(row.price).times(100).round()),new Decimal(0));
const tax=base.times(doc.tax).div(100).round();
assert.deepEqual([net,vat,gross],[base.toNumber(),tax.toNumber(),base.add(tax).toNumber()]);
assert.deepEqual([net,vat,gross],[amounts.netCents,amounts.taxCents,amounts.grossCents]);
for(const [format,ext] of Object.entries({tendering:"tendering",gaeb:"x82",x80:"x80",x81:"x81",onorm:"onlv",sia:"crbx",e1s:"e1s",layout:"layout.json",pdf:"pdf",xlsx:"xlsx",csv:"csv"})){
  const result=await encode(doc,format,false);
  const bytes=typeof result==="string"?new TextEncoder().encode(result):result;
  const [reopened]=await decode(bytes,"Riverside."+ext);
  if(format==="e1s"){
    const positions=d=>d.items.filter(row=>row.kind==="item").map(({title,unit,price,quantity})=>[title,unit.normalize("NFKC"),price,quantity]);
    assert.deepEqual(positions(reopened),positions(doc));
    assert.deepEqual(totals(reopened).grossCents,amounts.grossCents);
    assert.deepEqual(reopened.items.map(row=>row.title),["Leistungsverzeichnis",...doc.items.map(row=>row.title)]);
    assert.equal(reopened.client,"");
    assert.ok(reopened.items.every(row=>row.code.startsWith("999")));
  }else assert.deepEqual(reopened,doc,format);
  console.log("Authored bill verified",format);
}
const descriptor=read("../../../🌎️hub/🧩️compositions/📑️tender/🧩️component/🔣️.json");
const editors=descriptor.manifest.apps.filter(app=>app.role==="editor");
assert.equal(editors.length,12);
for(const editor of editors)for(const [id,args] of steps){
  const cmd=editor.commands.find(command=>command.id===id);
  assert.ok(cmd,editor.id+" · "+id);
  for(const key of Object.keys(args))assert.ok(cmd.args.some(arg=>arg.id===key));
  for(const arg of cmd.args)if(arg.required)assert.ok(arg.id in args);
  for(const locale of ["en","de"])assert.ok(cmd.label.native[locale]);
}
console.log("Native authoring, twelve command manifests, browser readback and independent decimal totals passed");
