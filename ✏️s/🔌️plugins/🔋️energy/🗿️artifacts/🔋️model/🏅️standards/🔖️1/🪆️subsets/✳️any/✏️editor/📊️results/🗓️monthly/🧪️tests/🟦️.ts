/** 🧪️ The TypeScript month reader agrees with the SQLite expectation over the same wire image as Rust. */
import assert from"node:assert/strict";
import{test}from"bun:test";
import{RESULT_FIELDS}from"../../🟦️.ts";
import{PublishedMonths}from"../🟦️.ts";
import law from"./🧫️fixtures/🔣️.json";
test("monthly surface colours, labels and captions match the independent expectation",()=>{
 const image=Buffer.from(law.imageHex,"hex");
 const months=new PublishedMonths({complete:true,totalBytes:image.length,read:(offset,count)=>offset+count<=image.length?new Uint8Array(image.subarray(offset,offset+count)):undefined});
 assert.deepEqual(months.periods,law.periods);
 assert.deepEqual(months.bounds,law.bounds);
 RESULT_FIELDS.forEach((field,column)=>law.periods.forEach((_,month)=>law.ids.forEach((_,row)=>{assert.equal(months.kwh(row,month,column),law.monthly[row]![month]![column]);assert.equal(months.color(row,month+1,field),law.colors[column]![month]![row]);})));
 for(const locale of["en","de"]as const){const expected=law.locales[locale];assert.equal(months.label(0,locale),expected.wholeRun);expected.captions.forEach((caption,index)=>assert.equal(months.caption(index+1,"conductionLoss",locale),caption));assert.equal(months.label(99,locale),expected.periods[1]);}
});
