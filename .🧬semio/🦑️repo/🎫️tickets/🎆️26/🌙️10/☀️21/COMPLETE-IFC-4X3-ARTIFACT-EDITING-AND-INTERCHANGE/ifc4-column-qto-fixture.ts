/** 🧱 Constructs native column quantity associations over the controlled Psets column. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import spec from "./IFC4-COLUMN-QTO-CASE.json";
import {inchColumnFixture} from "./ifc4-inch-column-fixture.ts";
const replace=(source:string,before:string,after:string)=>{assert.equal(source.split(before).length,2,before);return source.replace(before,()=>after)};
const append=(source:string,records:readonly string[])=>replace(source,"ENDSEC;\nEND-ISO-10303-21;",records.join("\n")+"\nENDSEC;\nEND-ISO-10303-21;");
/** 📐 Returns direct, reordered, inherited and unrelated-association cases. */
export function columnQtoFixture(unit:"metres"|"inches"){
 const native=inchColumnFixture().before;assert.equal(createHash("sha256").update(native).digest("hex"),spec.inchBaselineSha256);const values=spec[unit];let source=native;
 if(unit==="metres"){
  source=replace(source,"#12=IFCUNITASSIGNMENT((#1302,#9,#10,#11));","#12=IFCUNITASSIGNMENT((#8,#9,#10,#11));");
  source=replace(source,"#504=IFCRECTANGLEPROFILEDEF(.AREA.,$,#333,12.,18.);","#504=IFCRECTANGLEPROFILEDEF(.AREA.,$,#333,0.3,0.3);");
  source=replace(source,"#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,120.);","#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3.);");
  for(const record of ["#1300=IFCDIMENSIONALEXPONENTS(1,0,0,0,0,0,0);","#1301=IFCMEASUREWITHUNIT(IFCLENGTHMEASURE(0.0254),#8);","#1302=IFCCONVERSIONBASEDUNIT(#1300,.LENGTHUNIT.,'INCH',#1301);"])source=replace(source,record+"\n","");
 }
 const records=spec.records.map(line=>line.replace("{length}",values.lengthBefore).replace("{cross}",values.cross).replace("{volume}",values.volumeBefore));
 const before=append(source,records);let after=before;
 for(const [id,oldValue,newValue] of [[509,values.lengthBefore,values.lengthAfter],[1038,values.lengthBefore,values.lengthAfter],[1040,values.volumeBefore,values.volumeAfter],[1041,values.volumeBefore,values.volumeAfter]] as const){const line=after.split("\n").find(row=>row.startsWith("#"+id+"="));assert.ok(line);after=replace(after,line,replace(line,","+oldValue+(id===509?");":",$);"),","+newValue+(id===509?");":",$);")))}
 const permuted=replace(before,"(#1038,#1039,#1040,#1041)","(#1041,#1038,#1040,#1039)");
 const inherited=append(replace(before,records.find(line=>line.startsWith("#1043="))!+"\n",""),spec.typeRecords);
 const unrelatedOnColumn=replace(before,records.find(line=>line.startsWith("#1342="))!,records.find(line=>line.startsWith("#1342="))!.replace("(#201)","(#512)"));
 return {before,after,permuted,inherited,unrelatedOnColumn};
}
