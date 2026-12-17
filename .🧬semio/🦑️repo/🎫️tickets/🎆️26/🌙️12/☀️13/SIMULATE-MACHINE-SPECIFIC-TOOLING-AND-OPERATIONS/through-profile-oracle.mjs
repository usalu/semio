import { BoxGeometry, Vector3 } from 'three';
import { readFileSync } from 'node:fs';
const f = JSON.parse(readFileSync('✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/through-profile-line.json'));
function volume(bounds) {
  const size = bounds[1].map((x,i) => x-bounds[0][i]);
  const g = new BoxGeometry(...size).toNonIndexed(), p = g.getAttribute('position');
  let sum = 0;
  for (let i=0;i<p.count;i+=3) {
    const [a,b,c] = [i,i+1,i+2].map(j => [p.getX(j),p.getY(j),p.getZ(j)]);
    sum += (a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;
  }
  g.dispose(); return Math.abs(sum);
}
const actual = f.expected.pieces.map(volume), stock = volume([f.stock.min,f.stock.max]);
for (let i=0;i<2;i++) if (Math.abs(actual[i]-f.expected.volumes[i])>1e-9) throw Error('piece volume mismatch');
if (Math.abs(stock-actual[0]-actual[1]-f.expected.removedVolume)>1e-9) throw Error('kerf mismatch');
console.log(JSON.stringify({actual,removed:stock-actual[0]-actual[1]}));

for (const c of f.cases.filter(c => c.id === 'diagonal' || c.id === 'negative-diagonal' || c.id === 'reversed-diagonal')) {
  const [a,b] = [c.start,c.end];
  const dy = b[1]-a[1], dx = b[0]-a[0], offset = f.operation.kerf*Math.hypot(dx,dy)/(2*Math.abs(dx));
  if (c.travelLength !== undefined) {
    const direction = new Vector3(dx, dy, 0);
    const distance = direction.length() + 2 * new Vector3(0, offset, 0).projectOnVector(direction).length();
    if (Math.abs(distance - c.travelLength) > 1e-12) throw Error(c.id + ' travel mismatch');
    const restricted = f.cases.find(test => test.id === 'diagonal-exceeds-travel-with-lead');
    if (!(direction.length() < restricted.maxLength && restricted.maxLength < distance)) throw Error('lead length was not included in the limiting case');
  }
  const leftY = a[0] === 0 ? a[1] : b[1], rightY = a[0] === 1 ? a[1] : b[1];
  const { Shape, ExtrudeGeometry } = await import('three');
  const meshVolume = points => {
    const shape = new Shape(); shape.moveTo(...points[0]); points.slice(1).forEach(p => shape.lineTo(...p)); shape.closePath();
    const g = new ExtrudeGeometry(shape, {depth:0.02, bevelEnabled:false}), p=g.getAttribute('position'); let sum=0;
    for (let i=0;i<p.count;i+=3) { const [a,b,c]=[i,i+1,i+2].map(j=>[p.getX(j),p.getY(j),p.getZ(j)]); sum+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6; } g.dispose(); return Math.abs(sum);
  };
  const volumes=[meshVolume([[0,0],[1,0],[1,rightY-offset],[0,leftY-offset]]),meshVolume([[0,leftY+offset],[1,rightY+offset],[1,0.5],[0,0.5]])];
  for (const v of volumes) if (Math.abs(v-c.volumes[0])>1e-9) throw Error(c.id+' mismatch');
  console.log(c.id, volumes);
}

{
 const { Shape, ExtrudeGeometry } = await import('three');
 const delta=f.operation.kerf/2/Math.sqrt(0.8), l=.25-delta, h=.25+delta;
 const paths=[[[0,0],[2*l,0],[0,l]],[[2*h,0],[1,0],[1,.5],[0,.5],[0,h]]];
 const volumes=paths.map(points=>{ const shape=new Shape(); shape.moveTo(...points[0]); points.slice(1).forEach(p=>shape.lineTo(...p)); shape.closePath(); const g=new ExtrudeGeometry(shape,{depth:.02,bevelEnabled:false}),p=g.getAttribute('position'); let sum=0; for(let i=0;i<p.count;i+=3){const [a,b,c]=[i,i+1,i+2].map(j=>[p.getX(j),p.getY(j),p.getZ(j)]); sum+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;} g.dispose(); return Math.abs(sum); });
 const expected=f.cases.find(c=>c.id==='adjacent-edges').volumes; volumes.forEach((v,i)=>{if(Math.abs(v-expected[i])>1e-9)throw Error('adjacent mismatch');}); console.log('adjacent',volumes);
}
