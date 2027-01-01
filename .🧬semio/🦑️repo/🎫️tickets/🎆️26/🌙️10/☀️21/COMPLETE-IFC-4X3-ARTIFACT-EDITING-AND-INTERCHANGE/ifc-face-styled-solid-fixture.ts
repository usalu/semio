/** 🎨 Assigns four native colors to the original certified face owners. */
import {makeSubdividedPlanarFixture} from "./ifc-subdivided-planar-fixture.ts";
import {withPlanarSolidMap} from "./ifc-placed-mapped-solid-fixture.ts";
import mapping from "./ifc-placed-mapped-solid-cases.json";
import vector from "./ifc-face-styled-solid-cases.json";

export async function makeFaceStyledFixture(mode:"all"|"base"|"missing"|"ambiguous"="all",opaque=false){
 const mapped=withPlanarSolidMap(await makeSubdividedPlanarFixture(),mapping.cases[2]!);
 const rows=vector.faceIds.map((id,i)=>({id,rgba:vector.colors[i]!}));
 if(mode==="base"||mode==="missing")rows.pop();
 if(mode==="base")rows.push({id:2600,rgba:vector.base});
 if(mode==="ambiguous")rows.push({id:rows[0]!.id,rgba:vector.base});
 const step=(value:number)=>Number.isInteger(value)?value+".":String(value);
 const lines=rows.flatMap(({id,rgba:[r,g,b,a]},index)=>{
  const at=4200+index*4;
  return [
   `#${at}=IFCCOLOURRGB($,${[r!,g!,b!].map(step).join(",")});`,
   `#${at+1}=IFCSURFACESTYLESHADING(#${at},${step(opaque?0:1-a!)});`,
   `#${at+2}=IFCSURFACESTYLE($,.BOTH.,(#${at+1}));`,
   `#${at+3}=IFCSTYLEDITEM(#${id},(#${at+2}),$);`,
  ];
 });
 const end=mapped.lastIndexOf("ENDSEC;");
 if(end<0)throw Error("styled shell fixture has no data end");
 return mapped.slice(0,end)+lines.join("\n")+"\n"+mapped.slice(end);
}
