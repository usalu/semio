import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const web=createRequire(resolve(process.argv[2],"package.json"))("web-ifc"), api=new web.IfcAPI();
await api.Init();
const removed = process.argv[3] === "--removed";
const floor = process.argv[3] === "--floor";
const browser = floor || process.argv[3] === "--browser";
const vector = JSON.parse(await readFile(new URL("./ifc-wall-opening-author-cases.json", import.meta.url), "utf8"));
const filename = removed ? "./🗑️generated/ifc-wall-opening-browser-removed.ifc" : floor ? "./🗑️generated/ifc-wall-opening-browser-floor.ifc" : browser ? "./🗑️generated/ifc-wall-opening-browser.ifc" : "./ifc-wall-opening-authored.ifc";
const model = api.OpenModel(await readFile(new URL(filename, import.meta.url)));
try {
  assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");
  const hostId = browser ? 16 : 21;
  const host = api.GetLine(model, hostId);
  const relations = api.GetLineIDsWithType(model, web.IFCRELVOIDSELEMENT);
  const openings = api.GetLineIDsWithType(model, web.IFCOPENINGELEMENT);
  let voidId, openingId;
  assert.equal(relations.size(), removed ? 0 : 1);
  assert.equal(openings.size(), removed ? 0 : 1);
  if (removed) {
    const containment = api.GetLine(model, 25);
    assert.deepEqual(containment.RelatedElements.map(id => id.value), [hostId]);
    assert.equal(host.ObjectPlacement.value, 11);
  } else {
    voidId = relations.get(0);
    openingId = openings.get(0);
    const rel = api.GetLine(model, voidId);
    const opening = api.GetLine(model, openingId);
    const placement = api.GetLine(model, opening.ObjectPlacement.value);
    assert.equal(rel.RelatingBuildingElement.value, hostId);
    assert.equal(rel.RelatedOpeningElement.value, openingId);
    assert.equal(placement.PlacementRelTo.value, host.ObjectPlacement.value);
  }
  const mesh = api.GetFlatMesh(model, hostId);
  assert.equal(mesh.geometries.size(),1);
  const instance=mesh.geometries.get(0), geo=api.GetGeometry(model,instance.geometryExpressID);
  try {
    const vertices=api.GetVertexArray(geo.GetVertexData(),geo.GetVertexDataSize()),indices=api.GetIndexArray(geo.GetIndexData(),geo.GetIndexDataSize()), m=instance.flatTransformation;
    const point=i=>{const x=vertices[6*i],y=vertices[6*i+1],z=vertices[6*i+2];return [0,1,2].map(n=>m[n+12]+x*m[n]+y*m[n+4]+z*m[n+8]);};
    let v=0;
    for(let i=0;i<indices.length;i+=3){const [a,b,c]=[point(indices[i]),point(indices[i+1]),point(indices[i+2])];v+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}
    assert.ok(Math.abs(Math.abs(v)-(removed ? vector.host.profile.length * vector.host.profile.thickness * vector.host.profile.height : floor ? vector.floorOpening.expectedHostVolume : vector.opening.expectedHostVolume))<1e-5, "mesh volume "+Math.abs(v));
    console.log(JSON.stringify({volume:Math.abs(v),triangles:indices.length/3,host:hostId,opening:openingId ?? null,relation:voidId ?? null}));
  } finally {geo.delete();}
} finally {api.CloseModel(model);api.Dispose();}
