import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
const {orderedCargoProvenanceRowsV1} = await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts"));
const rows=JSON.parse(readFileSync(".cache/b/p/m/browser/prototype/modules/🪟️sourcing-module-windows/🧾️sources.json", "utf8")).rows as (string|null)[][];
const compare=(a:(string|null)[],b:(string|null)[])=>Buffer.compare(Buffer.from(a.join("\0")),Buffer.from(b.join("\0")));
const old=(source:(string|null)[][])=>{const ordered=[...source].sort(compare),digest=createHash("sha256").update(JSON.stringify([...ordered].sort(compare))).digest("hex");return {rows:ordered,digest};};
const shuffled=[...rows];let seed=123456789;for(let i=shuffled.length-1;i>0;i--){seed=(Math.imul(seed,1664525)+1013904223)>>>0;const j=seed%(i+1);[shuffled[i],shuffled[j]]=[shuffled[j]!,shuffled[i]!];}
for(const [name,input] of [["sorted",rows],["shuffled",shuffled]] as const){const expected=old(input),actual=orderedCargoProvenanceRowsV1(input);if(expected.digest!==actual.digest||JSON.stringify(expected.rows)!==JSON.stringify(actual.rows))throw Error("mismatch");const times:number[][]=[[],[]];for(let i=0;i<12;i++)for(const index of i%2?[1,0]:[0,1]){const start=performance.now();(index?orderedCargoProvenanceRowsV1:old)(input);const elapsed=performance.now()-start;if(i>1)times[index]!.push(elapsed);}for(const values of times)values.sort((a,b)=>a-b);console.log(JSON.stringify({name,rows:input.length,oldMedianMs:times[0]![5],newMedianMs:times[1]![5],digest:actual.digest}));}
