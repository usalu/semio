import { expect, test } from "bun:test";
import { Vector3 } from "three";
import { authoredValue, newConstructionPlane, planeRecord, materialRecord } from "./cad-materials-plane-records.mjs";
import fixture from "./cad-materials-plane-records.json";

test("the exported plane is identified by its addition and keeps its ID and frame on rename and reload", () => {
  const older = { ...fixture.created, id: "another-plane" };
  const before = { constructionPlanes: [older] };
  const created = newConstructionPlane(before, { constructionPlanes: [older, fixture.created] });
  expect(created).toEqual(fixture.created);
  const x = new Vector3().fromArray(created.xAxis);
  const y = new Vector3().fromArray(created.yAxis);
  expect([x.length(), y.length(), x.dot(y), x.cross(y).length()]).toEqual([1, 1, 0, 1]);
  const renamed = { ...created, label: fixture.renamed };
  const reloaded = JSON.parse(JSON.stringify({ constructionPlanes: [older, renamed] }));
  expect(planeRecord(reloaded, renamed)).toEqual(renamed);
  expect(() => planeRecord({ constructionPlanes: [older, { ...renamed, origin: [0, 0, 0] }] }, renamed)).toThrow();
  expect(() => newConstructionPlane(before, { constructionPlanes: [older, fixture.created, fixture.created] })).toThrow();
});

test("material state is resolved using the stored object layer ID, even with a same-name layer", () => {
  const property = (key, value) => ({ key, value: { kind: "text", value } });
  const elements = [{ id: "another-object" }, { id: fixture.object, psets: [{ name: "cad", properties: [property("layer", fixture.layer.id)] }] }];
  const source = { layers: [{ ...fixture.layer, id: "wrong-walls", material: "steel" }, fixture.layer], models: [{ semioModel: { elements } }] };
  const rendered = { id: fixture.object, color: fixture.materials.timber };
  expect(materialRecord(source, fixture.layer, rendered, undefined)).toEqual({ material: "timber", colour: "#b98a54" });
  elements[1].psets[0].properties.push(property("material", "steel"));
  expect(materialRecord(source, fixture.layer, { ...rendered, color: fixture.materials.steel }, "steel")).toEqual({ material: "steel", colour: "#8a929c" });
  expect(() => materialRecord(source, fixture.layer, rendered, undefined)).toThrow();
  elements[1].psets[0].properties.pop();
  const reloaded = JSON.parse(JSON.stringify(source));
  expect(authoredValue(reloaded.models[0].semioModel.elements[1], "material")).toBeUndefined();
  expect(materialRecord(reloaded, fixture.layer, rendered, undefined)).toEqual({ material: "timber", colour: "#b98a54" });
  expect(() => materialRecord(reloaded, { ...fixture.layer, id: "wrong-walls" }, rendered, undefined)).toThrow();
});
