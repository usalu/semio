import assert from "node:assert/strict";

type Finding=Readonly<{key:string;text:string}>;
/** 🧮️ Accounts for distinct expected diagnostic identities across overlapping virtual windows. */
export function createFindingCoverageV1(expected:readonly string[],prefix:string,checks?:Readonly<{message:(id:string)=>string;firstOrdinal:number}>){
 const wanted=new Set(expected),byId=new Map<string,string>(),byKey=new Map<string,string>(),rank=new Map(expected.map((id,index)=>[id,index]));
 assert.ok(expected.length&&wanted.size===expected.length&&prefix&&expected.every(id=>id.startsWith(prefix)),"Distinct expected finding identities required");
 const escaped=prefix.replace(/[.*+?^\u0024{}()|[\]\\]/g,"\\$&"),pattern=new RegExp(escaped+"[0-9]{6}(?![0-9])","g");
 return {
  observe(rows:readonly Finding[]){
   let previous=-1;
   for(const row of rows){
    assert.ok(row.key&&row.text.includes("requirement.orphan"),"Expected orphan diagnostic required");
    const matches=row.text.match(pattern)??[];assert.equal(matches.length,1,"One finding identity required");const id=matches[0]!;
    assert.ok(wanted.has(id),"Unexpected finding identity: "+id);
    if(checks){const index=rank.get(id)!;assert.ok(index>previous,"Finding window is out of order");previous=index;assert.ok(row.text.includes(checks.message(id)),"Finding message changed: "+id);const ordinal=row.key.match(/architect-checks\.diagnostic\.(\d+)(?!\d)/);assert.equal(Number(ordinal?.[1]),checks.firstOrdinal+index,"Finding ordinal changed: "+id);}
    assert.ok(!byId.has(id)||byId.get(id)===row.key,"Finding identity has multiple diagnostics: "+id);
    assert.ok(!byKey.has(row.key)||byKey.get(row.key)===id,"Diagnostic identity changed: "+row.key);
    byId.set(id,row.key);byKey.set(row.key,id);
   }
   return byId.size;
  },
  finish(){assert.equal(byId.size,wanted.size,"Incomplete finding identity coverage");for(const id of wanted)assert.ok(byId.has(id),"Missing finding identity: "+id)},
 };
}
