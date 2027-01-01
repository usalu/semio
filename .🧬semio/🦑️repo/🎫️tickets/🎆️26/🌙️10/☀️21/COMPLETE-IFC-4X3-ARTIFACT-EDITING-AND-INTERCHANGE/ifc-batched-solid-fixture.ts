/** 🧰 Authors two independent IFC occurrences sharing a certified native type map. */
import {makeFaceStyledFixture} from "./ifc-face-styled-solid-fixture.ts";

export async function makeSharedSolidFixture(){
 const source=await makeFaceStyledFixture();
 const statements=[
  "#5001=IFCBUILDINGELEMENTPROXY('0TEXTUREPANEL000000002',$,'Second textured panel',$,$,#1003,#5002,$,.NOTDEFINED.);",
  "#5002=IFCPRODUCTDEFINITIONSHAPE($,$,(#5006));",
  "#5006=IFCSHAPEREPRESENTATION(#2,'Body','MappedRepresentation',(#5007));",
  "#5007=IFCMAPPEDITEM(#44,#5008);",
  "#5008=IFCCARTESIANTRANSFORMATIONOPERATOR3DNONUNIFORM(#4001,#4002,#5000,2.,$,3.,4.);",
  "#5000=IFCCARTESIANPOINT((27.,18.,35.));",
 ];
 const end=source.lastIndexOf("ENDSEC;");
 if(end<0)throw Error("shared shell fixture has no data end");
 return source.slice(0,end)+statements.join("\n")+"\n"+source.slice(end);
}
