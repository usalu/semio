/** 🎨 Adds one authored style to the certified IFC body without changing its topology. */
import {makePlanarConvexFixture} from "./ifc-planar-convex-solid-fixture.ts";
import {withPlanarSolidMap} from "./ifc-placed-mapped-solid-fixture.ts";
import mapping from "./ifc-placed-mapped-solid-cases.json";
import vectors from "./ifc-styled-solid-preview.json";

export async function makeStyledSolidFixture(mode:"valid"|"conflicting-direct-style"|"one-sided-style"="valid"){
 const mapped=withPlanarSolidMap(await makePlanarConvexFixture(),mapping.cases[2]!);
 const {target,rgb,transparency,side}=vectors.style;
 const statements=[
  "#4100=IFCCOLOURRGB($,"+rgb.join(",")+");",
  "#4101=IFCSURFACESTYLESHADING(#4100,"+transparency+");",
  "#4102=IFCSURFACESTYLE($,."+(mode==="one-sided-style"?"POSITIVE":side)+".,(#4101));",
  "#4103=IFCSTYLEDITEM(#"+target+",(#4102),$);",
  ...(mode==="conflicting-direct-style"?["#4104=IFCSTYLEDITEM(#"+target+",(#4102),$);"]:[]),
 ];
 const end=mapped.lastIndexOf("ENDSEC;");
 if(end<0)throw Error("styled solid fixture has no data end");
 return mapped.slice(0,end)+statements.join("\n")+"\n"+mapped.slice(end);
}
