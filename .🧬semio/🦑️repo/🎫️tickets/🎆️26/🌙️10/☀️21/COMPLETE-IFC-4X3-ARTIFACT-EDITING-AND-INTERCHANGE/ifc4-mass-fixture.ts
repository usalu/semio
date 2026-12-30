/** 🧪 Derive an explicitly synthetic private mass from an independently checked IFC4 property chain. */
import { resolve } from "node:path";
export const fixture = resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");
export async function massFixture(id: string) {
  let source = await Bun.file(fixture).text();
  source = source.replace("'Span',$,IFCLENGTHMEASURE(3.)", "'SyntheticMass',$,IFCMASSMEASURE(3.)");
  if (id !== "missing") {
    source = source.replace("(#8,#9,#10,#11)", "(#8,#9,#10,#11,#999994" + (id === "duplicate" ? ",#999993" : "") + ")");
    const prefix = id === "gram" ? "$" : id === "milli" ? ".MILLI." : ".KILO.";
    let rows = `#999994=IFCSIUNIT(*,.MASSUNIT.,${prefix},.GRAM.);\n`;
    if (id === "duplicate") rows += "#999993=IFCSIUNIT(*,.MASSUNIT.,$,.GRAM.);\n";
    source = source.replace("ENDSEC;\nEND-ISO-10303-21;", rows + "ENDSEC;\nEND-ISO-10303-21;");
  }
  if (id === "explicit") source = source.replace("IFCMASSMEASURE(3.),$", "IFCMASSMEASURE(3.),#999994");
  if (id === "shared") source = source.replace("ENDSEC;\nEND-ISO-10303-21;", "#999992=IFCPROPERTYSET('0VVVVVVVVVVVVVVVVVVVVV',$,'Shared',$,(#1197));\nENDSEC;\nEND-ISO-10303-21;");
  return source;
}
