/** 🧰 Authors one alternate occurrence frame on the planar solid fixture. */
import mapping from "./ifc-placed-mapped-solid-cases.json";
type Mapping={axis1:number[]|null;axis2:number[]|null;scale:number[]};
const step=(values:number[])=>"("+values.map(value=>value+".").join(",")+")";
export function withPlanarSolidMap(source:string,row:Mapping){
 const anchor="#2008=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#47,1.,$);";
 if(source.split(anchor).length!==2)throw Error("mapped fixture changed");
 const data=[
  "#4000=IFCCARTESIANPOINT("+step(mapping.origin)+");",
  ...(row.axis1?["#4001=IFCDIRECTION("+step(row.axis1)+");"]:[]),
  ...(row.axis2?["#4002=IFCDIRECTION("+step(row.axis2)+");"]:[]),
 ];
 const [u,v,w]=row.scale,x=row.axis1?"#4001":"$",y=row.axis2?"#4002":"$";
 const operator=v===u&&w===u?"IFCCARTESIANTRANSFORMATIONOPERATOR3D("+x+","+y+",#4000,"+u+".,$)":
  "IFCCARTESIANTRANSFORMATIONOPERATOR3DNONUNIFORM("+x+","+y+",#4000,"+u+".,$,"+v+".,"+w+".)";
 return source.replace(anchor,()=>["#2008="+operator+";",...data].join("\n"));
}
