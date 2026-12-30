import { makeMeasureFixture } from "./ifc-measure-property-fixture.ts";
import vectors from "./ifc-angle-measure-cases.json";

/** 📐 Builds a native IFC fixture with explicit and project radian units. */
export async function makeAngleFixture() {
  return (await makeMeasureFixture())
    .replace("IFCMASSMEASURE(12.5)","IFCPLANEANGLEMEASURE(12.5)")
    .replace("IFCTIMEMEASURE(2.5)","IFCPOSITIVEPLANEANGLEMEASURE(2.5)")
    .replace(".MASSUNIT.,.KILO.,.GRAM.",".PLANEANGLEUNIT.,$,.RADIAN.");
}

/** 🎯 Produces the exact expected source after both edits. */
export function expectedAngleSource(source: string) {
  for (const row of vectors.properties) source=source.replace(row.type+"("+row.before+")",row.type+"("+row.after+")");
  return source;
}
