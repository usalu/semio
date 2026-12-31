/** 🧪 Supplies controlled positive Psets cases for virtual column regression tests. */
import assert from "node:assert/strict";
import {columnQtoPsetsFixture} from "./ifc4-column-qto-psets-fixture.ts";
import {millimetrePsets} from "./ifc-r335-fixture.ts";
const once=(source:string,before:string,after:string)=>{assert.equal(source.split(before).length,2,before);return source.replace(before,()=>after)};
/** 📐 Returns the Psets derivative with independently unproved numeric associations detached. */
export function safeMetrePsets(){return columnQtoPsetsFixture().before}
/** 📏 Returns the equivalent native millimetre case with SI area and volume. */
export function safeMillimetrePsets(){columnQtoPsetsFixture();let source=millimetrePsets();source=once(source,"#1201=IFCRELDEFINESBYPROPERTIES('3TaEAiY50LVUaZa7JYZCcU',$,$,$,(#512),#1200);\n","");source=once(source,"(#137,#139)","(#139)");return once(source,"#1038=IFCQUANTITYLENGTH('Length',$,$,3.,$);","#1038=IFCQUANTITYLENGTH('Length',$,$,3000.,$);")}
/** 🧾 Produces the exact four source-slot expectation for the reviewed fixture values. */
export function expectedColumnQto(source:string,value:string){
 const mm=source.includes("#8=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);"),values:Record<string,string>=mm?{"4000.":"0.36","4000.0":"0.36"}:{"0.5":"0.045","4.":"0.36","4.5":"0.405","5.":"0.45"},volume=values[value];assert.ok(volume,"Unsupported regression value");let result=source;
 for(const [id,before,after] of [[509,mm?"3000.":"3.",value],[1038,mm?"3000.":"3.",value],[1040,"0.27",volume],[1041,"0.27",volume]] as const){const row=result.split("\n").find(line=>line.startsWith("#"+id+"="));assert.ok(row);const suffix=id===509?");":",$);";result=once(result,row,once(row,","+before+suffix,","+after+suffix))}
 return result;
}
