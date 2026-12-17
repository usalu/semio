import { Box3, BoxGeometry, Vector3 } from "three";
import { readFileSync } from "node:fs";
const fixture = JSON.parse(readFileSync(new URL("./metal-bandsaw-crosscut.json", import.meta.url), "utf8"));
const near = (a,b) => Math.abs(a-b) < 1e-9;
function meshVolume(bounds) {
  const size = new Vector3(...bounds[1]).sub(new Vector3(...bounds[0]));
  const geometry = new BoxGeometry(size.x,size.y,size.z).toNonIndexed(), position = geometry.getAttribute("position");
  let signed = 0;
  for (let i=0;i<position.count;i+=3) {
    const a = new Vector3().fromBufferAttribute(position,i), b = new Vector3().fromBufferAttribute(position,i+1), c = new Vector3().fromBufferAttribute(position,i+2);
    signed += a.dot(b.cross(c))/6;
  }
  geometry.dispose();
  return Math.abs(signed);
}
function plan(test) {
  const stock={...fixture.stock,...test.stock}, machine={...fixture.machine,...test.machine};
  const delta=(test.cut?.x ?? fixture.cut.x)-fixture.cut.x;
  const shift = point => [point[0]+delta,point[1],point[2]];
  const cut={...fixture.cut,approach:shift(fixture.cut.approach),contact:shift(fixture.cut.contact),finish:shift(fixture.cut.finish),...test.cut};
  const [min,max]=[stock.min,stock.max], [x0,y0,z0]=min, [x1,y1,z1]=max, half=machine.kerf/2;
  const vectors=[min,max,cut.approach,cut.contact,cut.finish];
  if (!vectors.flat().every(Number.isFinite) || ![machine.kerf,machine.bladeWidth,machine.throatDepth,machine.maxCutHeight,machine.minimumClampLength,machine.minimumOffcutLength,machine.approachClearance,cut.x].every(Number.isFinite)) return null;
  if (stock.material!=="mildSteel" || stock.shape!=="certifiedAlignedBox" || cut.clampSide!=="minX" || machine.kerf<=0 || machine.bladeWidth<=0 || machine.minimumClampLength<=0 || machine.minimumOffcutLength<=0 || machine.approachClearance<=0 || x1<=x0 || y1<=y0 || z1<=z0 || y1-y0>machine.throatDepth || z1-z0>machine.maxCutHeight) return null;
  const left=cut.x-half, right=cut.x+half;
  if (left-x0<machine.minimumClampLength || x1-right<machine.minimumOffcutLength) return null;
  const [a,c,e]=[cut.approach,cut.contact,cut.finish].map(point=>new Vector3(...point));
  if (![a.x,c.x,e.x].every(x=>near(x,cut.x)) || !near(a.y,c.y) || !near(c.y,e.y) || c.y<y0 || c.y>y1 || !near(c.z,z1) || !near(e.z,z0) || a.z-c.z<machine.approachClearance-1e-12) return null;
  const sweep=new Box3(new Vector3(left,y0,z0),new Vector3(right,y1,a.z+machine.bladeWidth));
  if ((test.occupied??[]).some(([lo,hi])=>sweep.intersectsBox(new Box3(new Vector3(...lo),new Vector3(...hi))))) return null;
  return {pieces:[[min,[left,y1,z1]],[[right,y0,z0],max]],approachTravel:a.distanceTo(c),cuttingTravel:c.distanceTo(e)};
}
for (const test of fixture.cases) {
  const result=plan(test);
  if (Boolean(result)!==test.admitted) throw Error(test.id+": admission mismatch");
  if (!result) continue;
  const volumes=result.pieces.map(meshVolume), stock=meshVolume([fixture.stock.min,fixture.stock.max]);
  if (JSON.stringify(result.pieces)!==JSON.stringify(fixture.expected.pieces)) throw Error(test.id+": bounds mismatch");
  if (!volumes.every((value,i)=>near(value,fixture.expected.pieceVolumes[i])) || !near(stock-volumes[0]-volumes[1],fixture.expected.removedVolume) || !near(result.approachTravel,fixture.expected.approachTravel) || !near(result.cuttingTravel,fixture.expected.cuttingTravel)) throw Error(test.id+": geometry mismatch");
  console.log(JSON.stringify({id:test.id,pieceVolumes:volumes,removedVolume:stock-volumes[0]-volumes[1],approachTravel:result.approachTravel,cuttingTravel:result.cuttingTravel}));
}
console.log(JSON.stringify({cases:fixture.cases.length,accepted:fixture.cases.filter(test=>test.admitted).length}));
