import { buildSectionPaginationIfcV1 } from "./bim-section-pagination-ifc.ts";

type RecordValue = Record<string, unknown>;
const record = (value: unknown): RecordValue => {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Expected IFC native object");
  return value as RecordValue;
};
const near = (value: unknown, expected: number): boolean =>
  typeof value === "number" && Number.isFinite(value) && Math.abs(value-expected) <= 1e-6;

/** 🧱 Produces a separate centered-profile fixture while preserving the original fixture bytes. */
export function centeredWallFixtureV1() {
  const fixture = buildSectionPaginationIfcV1();
  const before = "#16=IFCCARTESIANPOINT((0.35,0.));", after = "#16=IFCCARTESIANPOINT((0.,0.));";
  if (fixture.ifc.split(before).length !== 2) throw new Error("Unexpected wall profile source");
  const source = fixture.ifc.replace(before,after);
  if (Bun.SHA256.hash(source,"hex") !== "82082f1a27ff9165609e8d5d1faa646d19bf3702d65c569d6a2751c2ca114492") throw new Error("Centered wall IFC bytes changed");
  return { source, products: fixture.products };
}

/** 📐 Checks the exact physical wall axes and dimensions derived from the IFC placements. */
export function verifyCenteredWallModelV1(value: unknown) {
  const model=record(value),walls=record(model.walls),types=record(model.wall_types),columns=record(model.columns);
  const products=centeredWallFixtureV1().products.filter(row=>row.kind==="wall");
  if (products.length!==66 || Object.keys(walls).length!==products.length || Object.keys(columns).length!==4) throw new Error("Unexpected imported IFC population");
  const ids:string[]=[];
  for(const product of products) {
    const id="ifc-"+product.guid,wall=record(walls[id]),line=record(record(wall.axis).Line),start=record(line.start),end=record(line.end);
    if(typeof wall.wall_type!=="string")throw new Error("Missing wall type");
    const type=record(types[wall.wall_type]);
    if(!Array.isArray(type.layers))throw new Error("Missing wall layers");
    const thickness=type.layers.reduce((sum:number,layer:unknown)=>{const v=record(layer).thickness;return typeof v==="number"?sum+v:NaN;},0);
    const top=record(record(wall.top).Unconnected),width=product.size[0],x=product.centre[0],y=product.centre[1];
    if(wall.location!=="Center"||!near(start.x,x-width)||!near(end.x,x)||!near(start.y,y)||!near(end.y,y)||
      !near(thickness,product.size[1])||!near(wall.base_offset,0)||!near(top.height,product.height))throw new Error("Native wall differs from physical IFC: "+id);
    ids.push(id);
  }
  return { walls: ids.length, ids };
}
