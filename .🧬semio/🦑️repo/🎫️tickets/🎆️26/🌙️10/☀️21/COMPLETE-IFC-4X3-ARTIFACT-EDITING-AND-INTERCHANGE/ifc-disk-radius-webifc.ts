/** ⚪ Independently read the actual edited pipe and its geometry with WebIFC. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { diskRadiusFixture } from "./ifc-disk-radius-fixture.ts";
const pkg = resolve(import.meta.dirname, "🗑️generated/web-ifc-proof");
assert.equal((await Bun.file(resolve(pkg, "package.json")).json()).version, "0.0.81");
const web = createRequire(resolve(pkg, "package.json"))(resolve(pkg, "web-ifc-api-node.js")), api = new web.IfcAPI();
const bytes = new Uint8Array(await Bun.file(resolve(import.meta.dirname, "🗑️generated/disk-radius-browser.ifc")).arrayBuffer());
assert.equal(new TextDecoder().decode(bytes), diskRadiusFixture(true).replace("IFCSWEPTDISKSOLID(#4012,500.,250.,$,$)", "IFCSWEPTDISKSOLID(#4012,700.,250.,$,$)"));
await api.Init(); const model = api.OpenModel(bytes);
try {
  const disk = api.GetLine(model, 1021), product = api.GetLine(model, 1000), geometry = api.GetFlatMesh(model, 1000).geometries;
  assert.equal(disk.Radius.value, 700); assert.equal(disk.InnerRadius.value, 250); assert.equal(disk.Directrix.value, 4012); assert.equal(product.expressID, 1000); assert.ok(geometry.size() > 0);
  const piece = geometry.get(0), mesh = api.GetGeometry(model, piece.geometryExpressID);
  try {
    const data=api.GetVertexArray(mesh.GetVertexData(),mesh.GetVertexDataSize()),indices=api.GetIndexArray(mesh.GetIndexData(),mesh.GetIndexDataSize()),m=piece.flatTransformation,points:number[][]=[];
    for(let i=0;i<data.length;i+=6)points.push([0,1,2].map(k=>m[k]*data[i]+m[k+4]*data[i+1]+m[k+8]*data[i+2]+m[k+12]));
    let signed=0;for(let i=0;i<indices.length;i+=3){const [a,b,c]=[points[indices[i]],points[indices[i+1]],points[indices[i+2]]];signed+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}
    const volume=Math.abs(signed),expected=11*Math.sin(2*Math.PI/11)/2*(0.7**2-0.25**2)*5;
    assert.ok(Math.abs(volume-expected)<1e-5,`volume ${volume} versus ${expected}`);
    console.log(JSON.stringify({version:"0.0.81",synthetic:true,product:1000,outer:700,inner:250,triangles:indices.length/3,volume,polygonOracle:expected,sha256:createHash("sha256").update(bytes).digest("hex")}));
  }
  finally { mesh.delete(); }
} finally { api.CloseModel(model); api.Dispose(); }
