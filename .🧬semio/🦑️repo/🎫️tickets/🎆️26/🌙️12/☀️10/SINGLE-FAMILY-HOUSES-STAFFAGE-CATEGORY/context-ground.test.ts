import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { Box3, Matrix4, Triangle, Vector2, Vector3 } from "three";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { sceneOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🔦️scene/🟦️.ts";
import { houseContext, withHouseContext } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

for (const [id] of fixture.sites) test(String(id), () => {
  const asset = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/" + id + "/🔣️.json", "utf8")).asset;
  const model = withHouseContext(asset, 6);
  const state = evaluate(model, { kind: "pose", pose: model.presentation.defaultPose }, { kind: "scale", scale: { denominator: 50 } });
  const worlds = worldSolids(model, state.bones, 50, "body");
  const scene = sceneOf(worlds.slice(0, asset.volumes[50].body.length));
  const { solids } = houseContext(asset, 6);
  const failures: string[] = [];
  const court=fixture.courts.find(v=>v.house===id);
  if(court){
    const player=new Box3();
    for (const piece of worlds.filter(s=>s.id.startsWith("visitor-"))) player.union(new Box3().setFromArray(piece.positions));
    expect(player.min.y).toBeCloseTo(court.level,2);
    player.min.y=court.level+0.01;
    for(const s of worlds){
      if(s.id.startsWith("visitor-")||!player.intersectsBox(new Box3().setFromArray(s.positions))) continue;
      const v=(i:number)=>new Vector3().fromArray(s.positions,3*s.indices[i]);
      for(let i=0;i<s.indices.length;i+=3) if(player.intersectsTriangle(new Triangle(v(i),v(i+1),v(i+2)))) {
        failures.push("player overlaps "+s.id);
        break;
      }
    }
    for (const denominator of [50,100,200,500]){
      const current = evaluate(model, { kind: "pose", pose: model.presentation.defaultPose }, { kind: "scale", scale: { denominator } });
      const volume=model.volumes[denominator];
      const body=volume.body.filter(s=>s.id===court.floor || s.id.startsWith("visitor-shoe-"));
      const posed=worldSolids({...model,volumes:{...model.volumes,[denominator]:{...volume,body}}},current.bones,denominator,"body");
      const floor=sceneOf(posed.filter(s=>s.id===court.floor));
      expect(posed.length).toBe(3);
      for(const s of posed.filter(s=>s.id.startsWith("visitor-shoe-"))){
        const bounds=new Box3().setFromArray(s.positions);
        const {x,z}=bounds.getCenter(new Vector3());
        expect(bounds.min.y).toBeCloseTo(court.level,2);
        expect(floor.column(x,z).some(hit=>Math.abs(hit.to-court.level)<0.001)).toBeTrue();
      }
    }
  }
  if(id==="corner-football-house"){
    const july=withHouseContext(asset,7);
    const body=july.volumes[50].body.filter(s=>s.id.startsWith("garden-")||s.id.includes("pv-fan-")||s.id==="solar-mast");
    const meshes=worldSolids({...july,volumes:{...july.volumes,50:{...july.volumes[50],body}}},state.bones,50,"body");
    const bounds=meshes.map(s=>({id:s.id,box:new Box3().setFromArray(s.positions)}));
    const plants=bounds.filter(s=>s.id.startsWith("garden-"));
    const assembly=bounds.filter(s=>!s.id.startsWith("garden-"));
    expect(assembly.length).toBe(16);
    const mast=assembly.find(s=>s.id==="solar-mast")!.box;
    const lawn=scene.solids.find(s=>s.id==="terrain-lawn")!;
    const streetEdge=new Box3().setFromArray(lawn.positions).min.z;
    const terrace=scene.solids.find(s=>s.id==="terrain-terrace")!;
    const pavingEdge=new Box3().setFromArray(terrace.positions).min.z;
    const fan=new Box3();
    for(const part of assembly){
      fan.union(part.box);
      if(part.id!=="solar-mast")expect(part.box.min.y).toBeGreaterThan(2.1);
    }
    const verge=fan.min.z-streetEdge, aisle=pavingEdge-mast.max.z;
    expect(verge).toBeGreaterThan(0.2);
    expect(aisle).toBeGreaterThan(1);
    for(const x of [fan.min.x,fan.max.x,mast.min.x,mast.max.x]){
      for(const z of [fan.min.z,fan.max.z,mast.min.z,mast.max.z]){
        const ground=scene.column(x,z).sort((a,b)=>b.to-a.to)[0];
        expect(ground?.solid.id).toBe("terrain-lawn");
      }
    }
    console.log("fan verge and terrace aisle",verge.toFixed(5),aisle.toFixed(5));

    let nearest=Infinity, pair="";
    for (const support of assembly) for (const plant of plants) {
      const gap=new Vector3(...["x","y","z"].map(k=>Math.max(0,plant.box.min[k]-support.box.max[k],support.box.min[k]-plant.box.max[k]))).length();
      if(gap<nearest){nearest=gap;pair=support.id+" / "+plant.id;}
      if(gap<fixture.minimumPanelSeparationM)failures.push(support.id+" near "+plant.id);
    }
    console.log("summer",plants.length,pair,nearest.toFixed(5));
  }
  for (const panel of solids.filter(s=>s.id.startsWith("pv-")&&!s.id.startsWith("pv-roof-"))) {
    const corners=panel.vertices.map(p=>new Vector3(...p));
    const axis=j=>corners[j].clone().sub(corners[0]).normalize();
    const transform=new Matrix4().makeBasis(axis(3),axis(4),axis(1)).setPosition(corners[0]).invert();
    const box=new Box3().setFromPoints(corners.map(p=>p.clone().applyMatrix4(transform))).expandByScalar(0.05);
    const outer=new Box3().setFromPoints(corners).expandByScalar(0.09);
    for (const {id,positions,indices} of scene.solids) {
      if(!outer.intersectsBox(new Box3().setFromArray(positions)))continue;
      const points=Array.from({length:positions.length/3},(_,j)=>new Vector3().fromArray(positions,j*3));
      points.forEach(v=>v.applyMatrix4(transform));
      for (let j=0;j<indices.length;j+=3) {
        if (box.intersectsTriangle(new Triangle(points[indices[j]],points[indices[j+1]],points[indices[j+2]]))) {
          failures.push(panel.id+" near "+id);
          break;
        }
      }
    }
  }
  for (const band of solids.filter(s=>s.id.startsWith("bed-")||s.id.startsWith("edging-"))) {
    for(const [x,y,z] of band.vertices.slice(band.vertices.length/2)){
      const top=scene.column(x,z).sort((a,b)=>b.to-a.to)[0];
      if(!top||Math.abs(top.to-y)>0.008||top.solid.material!=="lawn") failures.push([band.id,x.toFixed(2),z.toFixed(2),top?.solid.id,top?.to.toFixed(2)].join(" "));
    }
  }
  const panels = solids.filter(s => s.kind === "polyhedron" && s.id.startsWith("pv-roof-"));
  let minimum = Infinity;
  for (const [i, panel] of panels.entries()) {
    if(id==="twin-cantilever-house"){
      const roof=solids.find(s=>s.id==="mount-"+panel.id).p0[1]>9?"stair-house-roof":"roof-upper-finish";
      const top=scene.solids.find(s=>s.id===roof)!;
      const bounds=new Box3().setFromArray(top.positions);
      for(const [x,,z] of panel.vertices){
        const margin=Math.min(x-bounds.min.x,bounds.max.x-x,z-bounds.min.z,bounds.max.z-z);
        expect(margin,panel.id+" on "+roof).toBeGreaterThan(fixture.minimumPanelSeparationM);
      }
    }

    const height = solids.find(s => s.id === "mount-" + panel.id).p0[1];
    for (const [x,,z] of panel.vertices) {
      const top = scene.column(x,z).sort((a,b) => b.to-a.to)[0];
      if (!top || Math.abs(top.to-height)>fixture.panelCornerSupportToleranceM || !top.solid.id.includes("roof")) {
        failures.push([panel.id,x.toFixed(2),z.toFixed(2),top?.solid.id,top?.to.toFixed(2)].join(" "));
      }
    }
    const horizontal = ([x,,z]) => new Vector2(x,z);
    const a=panel.vertices.map(horizontal);
    for (const other of panels.slice(0,i)) {
      const b=other.vertices.map(horizontal);
      let separation=-Infinity;
      for (const vertices of [a,b]) for (const j of [1,3,4]) {
        const edge=vertices[j].clone().sub(vertices[0]);
        const normal=new Vector2(-edge.y,edge.x).normalize();
        const u=a.map(v=>v.dot(normal)),v=b.map(v=>v.dot(normal));
        separation=Math.max(separation,Math.min(...u)-Math.max(...v),Math.min(...v)-Math.max(...u));
      }
      if (separation<fixture.minimumPanelSeparationM) failures.push([panel.id,other.id,separation.toFixed(4)].join(" "));
      minimum=Math.min(minimum,separation);
    }
  }
  if(panels.length) console.log(id,panels.length,minimum.toFixed(4));
  for (const s of solids) {
    if (s.kind !== "capsule" || !s.id.match(/trunk$|stem-0$|^mount-|^solar-mast|^visitor-shoe/)) continue;
    const [x, y, z] = s.p0;
    if (s.id.startsWith("mount-") && !s.id.match(/roof|pergola|wave/)) continue;
    const top = scene.column(x + 0.0001, z + 0.0001).sort((a, b) => b.to - a.to)[0];
    const target = y + (s.id.endsWith("trunk") ? 0.06 : s.id.endsWith("stem-0") ? 0.025 : s.id.startsWith("visitor-shoe") ? -0.09 : 0);
    if (!top || Math.abs(top.to - target) > 0.008) failures.push([s.id, x.toFixed(1), z.toFixed(1), target.toFixed(2), top?.solid.id, top?.to.toFixed(2)].join(" "));
  }
  expect(failures).toEqual([]);
})
