import { ifcGuid } from "./bim-large-ifc.ts";

type ProductKind = "wall" | "column";
type Vector2 = readonly [number, number];

export type SectionFixtureProduct = Readonly<{
  guid: string;
  kind: ProductKind;
  centre: Vector2;
  size: Vector2;
  height: number;
}>;

const pageSize = 64;
const walls = 66;
const columns = 4;
const spacing = 0.95;
const wallWidth = 0.7;
const marker = Object.freeze({ start: [-1, 0] as const, end: [67, 0] as const });
const header = [
  "ISO-10303-21;",
  "HEADER;",
  "FILE_DESCRIPTION(('ViewDefinition [ReferenceView_V1.2]'),'2;1');",
  "FILE_NAME('section-pagination.ifc','2026-12-26T00:00:00',(''),(''),'semio acceptance','semio acceptance','');",
  "FILE_SCHEMA(('IFC4'));",
  "ENDSEC;",
  "DATA;",
];
const real = (value: number) => Number.isInteger(value) ? String(value) + "." : String(value);

/** 🧱 Authors one compact, coplanar row of IFC4 wall and column geometry for a Section pagination check. */
export function buildSectionPaginationIfcV1(): {
  ifc: string;
  products: readonly SectionFixtureProduct[];
  marker: typeof marker;
  pageSize: number;
} {
  const lines = [...header];
  let next = 1;
  const add = (value: string): string => {
    const id = "#" + next++;
    lines.push(id + "=" + value + ";");
    return id;
  };
  const origin = add("IFCCARTESIANPOINT((0.,0.,0.))");
  const frame = add(`IFCAXIS2PLACEMENT3D(${origin},$,$)`);
  const context = add(`IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,${frame},$)`);
  const unit = add("IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)");
  const units = add(`IFCUNITASSIGNMENT((${unit}))`);
  const project = add(`IFCPROJECT('${ifcGuid(1)}',$,'Section pagination',$,$,$,$,(${context}),${units})`);
  const buildingPlacement = add(`IFCLOCALPLACEMENT($,${frame})`);
  const building = add(`IFCBUILDING('${ifcGuid(2)}',$,'Section fixture',$,$,${buildingPlacement},$,$,.ELEMENT.,$,$,$)`);
  const storeyPlacement = add(`IFCLOCALPLACEMENT(${buildingPlacement},${frame})`);
  const storey = add(`IFCBUILDINGSTOREY('${ifcGuid(3)}',$,'Ground floor',$,$,${storeyPlacement},$,$,.ELEMENT.,0.)`);
  add(`IFCRELAGGREGATES('${ifcGuid(4)}',$,$,$,${project},(${building}))`);
  add(`IFCRELAGGREGATES('${ifcGuid(5)}',$,$,$,${building},(${storey}))`);
  const up = add("IFCDIRECTION((0.,0.,1.))");
  const centre = add("IFCCARTESIANPOINT((0.,0.))");
  const plane = add(`IFCAXIS2PLACEMENT2D(${centre},$)`);
  const wallCentre = add(`IFCCARTESIANPOINT((${real(wallWidth / 2)},0.))`);
  const wallPlane = add(`IFCAXIS2PLACEMENT2D(${wallCentre},$)`);

  const products: SectionFixtureProduct[] = [];
  const handles: string[] = [];
  for (let index = 0; index < walls + columns; index++) {
    const kind = index < walls ? "wall" : "column";
    const guid = ifcGuid(1000 + index);
    const x = Math.round(index * spacing * 100) / 100;
    const y = index % 2 ? 0.03 : -0.02;
    const size = kind === "wall" ? [wallWidth, 0.3] as const : [0.45, 0.45] as const;
    const height = 3;
    const placementX = kind === "wall" ? Math.round((x - wallWidth / 2) * 100) / 100 : x;
    const point = add(`IFCCARTESIANPOINT((${real(placementX)},${real(y)},0.))`);
    const axes = add(`IFCAXIS2PLACEMENT3D(${point},$,$)`);
    const placed = add(`IFCLOCALPLACEMENT(${storeyPlacement},${axes})`);
    const profileCentre = kind === "wall" ? wallPlane : plane;
    const profile = add(`IFCRECTANGLEPROFILEDEF(.AREA.,$,${profileCentre},${real(size[0])},${real(size[1])})`);
    const solid = add(`IFCEXTRUDEDAREASOLID(${profile},${frame},${up},${real(height)})`);
    const shape = add(`IFCSHAPEREPRESENTATION(${context},'Body','SweptSolid',(${solid}))`);
    const definition = add(`IFCPRODUCTDEFINITIONSHAPE($,$,(${shape}))`);
    const entity = kind === "wall" ? "IFCWALL" : "IFCCOLUMN";
    const predefined = kind === "wall" ? ".STANDARD." : ".COLUMN.";
    handles.push(add(`${entity}('${guid}',$,'Section target ${index + 1}',$,$,${placed},${definition},$,${predefined})`));
    products.push({ guid, kind, centre: [x, y], size, height });
  }
  add(`IFCRELCONTAINEDINSPATIALSTRUCTURE('${ifcGuid(6)}',$,$,$,(${handles.join(",")}),${storey})`);
  lines.push("ENDSEC;", "END-ISO-10303-21;", "");
  return { ifc: lines.join("\n"), products, marker, pageSize };
}
