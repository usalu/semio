import { makeMeasureFixture } from "./ifc-measure-property-fixture.ts";
import vectors from "./ifc-ratio-property-cases.json";

/** 📒 Adds native signed, positive and normalized ratio properties to the demo wall. */
export async function makeRatioFixture() {
  return (await makeMeasureFixture())
    .replace("IFCMASSMEASURE(12.5),#9920","IFCRATIOMEASURE(12.5),$")
    .replace("IFCTIMEMEASURE(2.5)","IFCPOSITIVERATIOMEASURE(2.5)")
    .replace("IFCLABEL('unchanged')","IFCNORMALISEDRATIOMEASURE(0.5)");
}

/** 🪡 Produces the source with the three admitted value tokens replaced. */
export function expectedRatioSource(source:string) {
  for(const vector of vectors.rows) source=source.replace(vector.type+"("+vector.before+")",vector.type+"("+vector.after+")");
  return source;
}
