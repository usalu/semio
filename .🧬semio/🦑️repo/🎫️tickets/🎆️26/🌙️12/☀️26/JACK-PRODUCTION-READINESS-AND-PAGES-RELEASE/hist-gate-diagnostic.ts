import assert from "node:assert/strict";
import {createHash} from "node:crypto";
const pin="102994b6c6ea55e435973a9644cc0b4dfc465d97e2eabb88a04a99db44cd2d90";
/** 🧾 Binds diagnostic bytes only; callers independently retain and authenticate both source cuts and the actual gate execution. */
export function bindHistoricalDiagnosticV1(bytes:Uint8Array):Readonly<{historicalCases:readonly string[];unionCases:readonly string[]}>{
 assert.equal(createHash("sha256").update(bytes).digest("hex"),pin,"Historical diagnostic changed");
 const data=JSON.parse(new TextDecoder().decode(bytes));
 assert.deepEqual(Object.keys(data).sort(),["absent","historicalCases","historicalCrates","historicalGroups","historicalSeeds","unionCases","unionCrates","unionGroups"].sort());
 assert.equal(data.historicalCrates,4346);assert.equal(data.unionCrates,4346);assert.equal(data.historicalGroups,516);assert.equal(data.unionGroups,516);assert.equal(data.historicalSeeds.length,24);assert.deepEqual(data.absent,[]);
 for(const cases of [data.historicalCases,data.unionCases]){
  assert(Array.isArray(cases));assert.equal(cases.length,5827);assert.equal(new Set(cases).size,cases.length);assert.deepEqual(cases,[...cases].sort());
  for(const value of cases){assert.equal(typeof value,"string");const row=JSON.parse(value);assert(Array.isArray(row)&&row.length===3&&typeof row[0]==="string"&&(row[1]===null||typeof row[1]==="string")&&typeof row[2]==="string");assert.equal(JSON.stringify(row),value)}
 }
 const union=new Set(data.unionCases);assert(data.historicalCases.every((x:string)=>union.has(x)));
 return {historicalCases:Object.freeze([...data.historicalCases]),unionCases:Object.freeze([...data.unionCases])};
}
