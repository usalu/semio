/** 🐘️ A large IFC4 file for the import check: one building, one storey and as many extruded walls, each with its own property set, as reach the asked size. Written wall by wall, so memory stays flat, and the same size always gives the same bytes. */
import { open } from "node:fs/promises";

const ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";

/** 🪪️ The 22-character IFC identifier of a running number. */
export function ifcGuid(number: number): string {
  let rest = number, text = "";
  for (let index = 0; index < 22; index += 1) { text = ALPHABET[rest % 64] + text; rest = Math.floor(rest / 64); }
  return text;
}

const HEADER = `ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [ReferenceView_V1.2]'),'2;1');
FILE_NAME('large.ifc','2026-12-22T00:00:00',(''),(''),'semio acceptance','semio acceptance','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCCARTESIANPOINT((0.,0.,0.));
#2=IFCAXIS2PLACEMENT3D(#1,$,$);
#3=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#2,$);
#4=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
#5=IFCUNITASSIGNMENT((#4));
#6=IFCPROJECT('${ifcGuid(1)}',$,'Large project',$,$,$,$,(#3),#5);
#7=IFCLOCALPLACEMENT($,#2);
#8=IFCBUILDING('${ifcGuid(2)}',$,'Large building',$,$,#7,$,$,.ELEMENT.,$,$,$);
#9=IFCBUILDINGSTOREY('${ifcGuid(3)}',$,'Ground floor',$,$,#7,$,$,.ELEMENT.,0.);
#10=IFCRELAGGREGATES('${ifcGuid(4)}',$,$,$,#6,(#8));
#11=IFCRELAGGREGATES('${ifcGuid(5)}',$,$,$,#8,(#9));
#12=IFCDIRECTION((0.,0.,1.));
`;

const real = (value: number) => (Number.isInteger(value) ? `${value}.` : String(value));

/** 🧱️ The lines of wall `index`, numbered from `first`; `wall` is the number of the wall itself. */
export function wallLines(index: number, first: number): { text: string; wall: number; next: number } {
  let id = first;
  const lines: string[] = [];
  const add = (entity: string) => { lines.push(`#${id}=${entity};`); return id++; };
  const x = (index % 200) * 6, y = Math.floor(index / 200) * 3;
  const origin = add(`IFCCARTESIANPOINT((${real(x)},${real(y)},0.))`);
  const axis = add(`IFCAXIS2PLACEMENT3D(#${origin},$,$)`);
  const placement = add(`IFCLOCALPLACEMENT(#7,#${axis})`);
  const centre = add("IFCCARTESIANPOINT((2.5,0.))");
  const plane = add(`IFCAXIS2PLACEMENT2D(#${centre},$)`);
  const profile = add(`IFCRECTANGLEPROFILEDEF(.AREA.,$,#${plane},5.,0.3)`);
  const solid = add(`IFCEXTRUDEDAREASOLID(#${profile},#2,#12,3.)`);
  const shape = add(`IFCSHAPEREPRESENTATION(#3,'Body','SweptSolid',(#${solid}))`);
  const product = add(`IFCPRODUCTDEFINITIONSHAPE($,$,(#${shape}))`);
  const wall = add(`IFCWALL('${ifcGuid(1000 + index * 4)}',$,'Wall ${index + 1}',$,$,#${placement},#${product},$,.STANDARD.)`);
  const properties = Array.from({ length: 8 }, (_, property) => add(`IFCPROPERTYSINGLEVALUE('Property ${property + 1}',$,IFCLABEL('Value ${property + 1} of wall ${index + 1}, written out so that a property set weighs what one of a real project weighs'),$)`));
  const set = add(`IFCPROPERTYSET('${ifcGuid(1001 + index * 4)}',$,'Acceptance_Set',$,(${properties.map((number) => `#${number}`).join(",")}))`);
  add(`IFCRELDEFINESBYPROPERTIES('${ifcGuid(1002 + index * 4)}',$,$,$,(#${wall}),#${set})`);
  return { text: `${lines.join("\n")}\n`, wall, next: id };
}

/** 🐘️ Writes the file of at least `bytes` bytes and answers how many walls it holds and how large it is. */
export async function writeLargeIfc(path: string, bytes: number): Promise<{ walls: number; bytes: number }> {
  const file = await open(path, "w");
  try {
    let written = Buffer.byteLength(HEADER), walls = 0, next = 13;
    await file.write(HEADER);
    const contained: number[] = [];
    let chunk = "";
    while (written < bytes || walls === 0) {
      const lines = wallLines(walls, next);
      chunk += lines.text;
      written += Buffer.byteLength(lines.text);
      contained.push(lines.wall);
      next = lines.next;
      walls += 1;
      if (chunk.length > 1 << 20) { await file.write(chunk); chunk = ""; }
    }
    const tail = `#${next}=IFCRELCONTAINEDINSPATIALSTRUCTURE('${ifcGuid(6)}',$,$,$,(${contained.map((number) => `#${number}`).join(",")}),#9);\nENDSEC;\nEND-ISO-10303-21;\n`;
    await file.write(chunk + tail);
    return { walls, bytes: written + Buffer.byteLength(tail) };
  } finally {
    await file.close();
  }
}
