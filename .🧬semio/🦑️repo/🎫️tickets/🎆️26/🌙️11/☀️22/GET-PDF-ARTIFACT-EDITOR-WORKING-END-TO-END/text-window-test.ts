import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { treeWindowDomAttributes } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🔭️virtual-window/🟦️.tsx";
import { textWindow, type Intent } from "./text-window-slice.ts";
const read=p=>JSON.parse(readFileSync(p,"utf8"));
const fixture=read(new URL("./text-window-cases.json",import.meta.url));
const Ajv=createRequire(process.cwd()+"/package.json")("ajv"), validate=new Ajv().compile(read(new URL("./text-window.schema.json",import.meta.url)));
assert.ok(validate(fixture),JSON.stringify(validate.errors));
const budgetSchema=read("🧰️framework/🔨️modules/🖱️ui/🧬️contract/📏️budget/🧬️schema/🔣️.json").const;
const budget=budgetSchema.documentNodes-1-budgetSchema.treeFixedHeadroom;
const observed=[];
for(const page of fixture.pages)for(const locale of fixture.locales)for(const report of [false,true]){
  const calls:Intent[]=[],seen:string[]=[],full=textWindow(page.objects,locale,0,0,budget,report,x=>calls.push(x));
  for(let offset=0;offset<full.logical.length;){
    const part=textWindow(page.objects,locale,offset,31,budget,report,x=>calls.push(x)), {section}=part;
    assert.ok(part.nodeCount<=budget);
    const dom=treeWindowDomAttributes(section.window,section.items!.length,section.windowKey,section.windowPath);
    assert.equal(dom!["data-tree-window-total"],full.logical.length);
    assert.equal(dom!["data-tree-window-offset"],offset);
    assert.equal(dom!["data-tree-window-length"],section.items!.length);
    assert.ok(section.items!.length>0);
    for(const item of section.items!){seen.push(item.id);item.onClick?.(undefined as never,undefined as never);}
    offset+=section.items!.length;
  }
  assert.deepEqual(seen,full.logical.map(x=>x.id));
  assert.deepEqual(calls,full.logical.flatMap(x=>x.intent?[x.intent]:[]));
  const visible=page.objects.filter(x=>!x.hidden);
  assert.deepEqual(calls.filter(x=>x.kind==="select").map(x=>x.object),["p0:paper",...visible.map(x=>x.id)]);
  assert.deepEqual(calls.filter(x=>x.kind==="follow").map(x=>x.object),visible.filter(x=>x.link).map(x=>x.id));
  observed.push({page:page.id,locale,report,total:full.logical.length,actions:calls});
  if(page.id==="dense")assert.ok(full.logical.length>budget);
}
mkdirSync(new URL("./🗑️generated/text-window/",import.meta.url),{recursive:true});
writeFileSync(new URL("./🗑️generated/text-window/observed.json",import.meta.url),JSON.stringify(observed));
console.log("typed tree projection: dense/empty, EN/DE, report on/off passed");
