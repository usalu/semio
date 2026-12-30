import { strict as assert } from "node:assert";
import Ajv from "ajv";
import { Triangle, Vector3 } from "three";

const fixture = await Bun.file(new URL("./door-epjson-area.fixture.json", import.meta.url)).json();
const schema = await Bun.file(new URL("./🗑️generated/energyplus-oracle/runtime/Energy+.schema.epJSON", import.meta.url)).json();
const points = fixture.vertices.map((v: number[]) => new Vector3(...v as [number, number, number]));
const area = new Triangle(points[0], points[1], points[2]).getArea() + new Triangle(points[0], points[2], points[3]).getArea();
assert.equal(area, fixture.areaM2);
assert.notEqual(area, fixture.oldAreaM2);
const fields: Record<string, string | number> = {surface_type:fixture.surfaceType, construction_name:fixture.construction, building_surface_name:fixture.host};
fixture.vertices.forEach((v: number[], i: number) => ["x", "y", "z"].forEach((axis, j) => fields[`vertex_${i+1}_${axis}_coordinate`] = v[j]!));
const validate = new Ajv({strict:false, validateSchema:false, formats:{vertices:true}}).compile(schema.properties["FenestrationSurface:Detailed"]);
assert.equal(validate({[fixture.name]:fields}), true, JSON.stringify(validate.errors));
assert.equal(validate({[fixture.name]:{...fields,surface_type:"NotAnOpening"}}), false);
console.log(`Three.js area ${area} m²; EnergyPlus 25.2 opening schema accepted Door and rejected an invalid type`);
