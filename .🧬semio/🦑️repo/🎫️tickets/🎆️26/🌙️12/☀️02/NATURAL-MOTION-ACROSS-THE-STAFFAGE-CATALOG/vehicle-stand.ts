/** 🛵 Checks both contact patches against posed, tessellated stand geometry. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Matrix4, Vector3, Triangle } from "three";
import v from "./vehicle-stand-vectors.json";
const root = resolve(import.meta.dir, "../../../../../../../");
const staffage = join(root,"🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluateDrawing } = await import(join(staffage,"🔨️modules/🧮️evaluation/🟦️.ts"));
const { solidOf } = await import(join(staffage,"🔨️modules/🧊️volume/🟦️.ts"));
const { tessellateSolid } = await import(join(root,"🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts"));
const read = (file:string) => JSON.parse(readFileSync(file,"utf8"));
const vector = (p:{x:number;y:number;z:number}) => new Vector3(p.x,p.y,p.z);
const results = [];
for (const test of v.assets) {
  const folder = join(staffage,"🗂️catalog",test.categoryFolder??"🚜️vehicles",test.asset);
  const asset = read(join(folder,"🔣️.json")).asset;
  const poses=test.timesS.map(timeS=>evaluateDrawing(asset,{kind:"clip",clip:test.clip,timeS}));
  for (const style of v.styles) {
    const rendition=read(join(folder,"🎭️styles",style,"🔣️.json")).rendition;
    for (const scale of v.scales) {
      const body=rendition.volumes[scale].body.filter(p=>p.bone==="stand");
      const drawings=rendition.representations[scale]?.geometry;
      const sets=[["volume",body],...Object.entries(drawings??{}).map(([view,shapes])=>[view,shapes.filter(p=>p.bone==="stand")])];
      for (const [view,parts] of sets) {
        const points:Vector3[]=[];
        const faces:Triangle[]=[];
        for (const p of parts) {
          if (!["loft","capsule","extrude"].includes(p.kind)) continue;
          const geometry=tessellateSolid(solidOf(p,p.material??"alloy"),{chordM:.0002,minSegments:16,maxSegments:48});
          const first=points.length;
          for (let i=0;i<geometry.positions.length;i+=3) {
            const [x,y,z]=geometry.positions.slice(i,i+3);
            points.push(new Vector3(x,y,-z));
          }
          for(let i=0;i<geometry.indices.length;i+=3) faces.push(new Triangle(...geometry.indices.slice(i,i+3).map(j=>points[first+j])));
        }
        let maxDistance=0, maxHeightDelta=0;
        for (const [i,pose] of poses.entries()) {
          const f=pose.bones.stand.frame;
          const world=new Matrix4().makeBasis(vector(f.u),vector(f.v),vector(f.w)).setPosition(vector(f.o));
          const vertices=points.map(p=>p.clone().applyMatrix4(world));
          for (const id of (test.pads??["stand-foot-left","stand-foot-right"])) {
            const {at,z}=pose.anchors[id];
            const anchor=new Vector3(at.x,at.y,z);
            const local=anchor.clone().applyMatrix4(world.clone().invert());
            const nearest=Math.min(...faces.map(face=>face.closestPointToPoint(local,new Vector3()).distanceTo(local)));
            maxDistance=Math.max(maxDistance,nearest);
            if(test.timesS[i]>=test.touchdownS) {
              const near=vertices.filter(p=>Math.abs(p.z-anchor.z)<.024);
              maxHeightDelta=Math.max(maxHeightDelta,Math.abs(Math.min(...near.map(p=>p.y))-anchor.y));
            }
          }
        }
        const pass=maxDistance<=v.maxPadDistanceM&&maxHeightDelta<=v.maxSupportHeightM;
        results.push({asset:test.asset,style,scale,view,maxDistance,maxHeightDelta,pass});
      }
    }
  }
}
const failed=results.filter(x=>!x.pass);
const name=process.argv[2]==="baseline"?"vehicle-stand-before.json":"vehicle-stand.json";
writeFileSync(join(import.meta.dir,"🗑️generated",name),JSON.stringify(results,null,2));
console.log(results.length,"stand drawings/volumes;",failed.length,"failed");
if(failed.length) process.exitCode=1;
