/** 📐 Exact reviewed millimetre expectations for the R336 browser case. */
import assert from "node:assert/strict";
export function expectedMmQto(source:string,value:string){
 const volumes:Record<string,string>={"4000.":"0.36","4000.0":"0.36","0.5":"0.000045","4.E0":"0.00036","4.":"0.00036"},volume=volumes[value];assert.ok(volume,"Unsupported R336 expectation");
 for(const [id,before,after] of [[509,"3000.",value],[1038,"3000.",value],[1040,"0.27",volume],[1041,"0.27",volume]] as const){const row=source.split("\n").find(line=>line.startsWith(`#${id}=`));assert.ok(row);const suffix=id===509?");":",$);",old=","+before+suffix,next=","+after+suffix;assert.equal(row.split(old).length,2);source=source.replace(row,row.replace(old,next))}return source;
}
