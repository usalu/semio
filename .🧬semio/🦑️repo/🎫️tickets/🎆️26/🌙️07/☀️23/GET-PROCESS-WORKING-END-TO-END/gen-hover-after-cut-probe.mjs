import { randomUUID } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';

const world = JSON.parse(await readFile(new URL('./process-actions-world.json', import.meta.url), 'utf8'));
const step = prefix => {
  const found = world.filter(item => item.name.startsWith(prefix));
  if (found.length !== 1) throw new Error(`Expected one step: ${prefix}`);
  return found[0];
};
const project = `(()=>{
  const w=window.__w,c=w.cam(),r=w.rect(),m=w.j('meshesJson')[0]?.data;
  if(!m?.faceIds?.length) throw new Error('No rendered pick faces');
  const sub=(a,b)=>a.map((v,i)=>v-b[i]),dot=(a,b)=>a.reduce((s,v,i)=>s+v*b[i],0),cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],unit=a=>a.map(v=>v/Math.hypot(...a));
  const forward=unit(sub(c.target,c.position)),right=unit(cross(forward,c.up)),up=cross(right,forward),scale=r.height/2/Math.tan(c.fov*Math.PI/360);
  const project=i=>{const p=sub(m.positions.slice(i*3,i*3+3),c.position),z=dot(p,forward);return [r.x+r.width/2+dot(p,right)*scale/z,r.y+r.height/2-dot(p,up)*scale/z,z]};
  const candidates=[];
  for(let i=0;i<m.indices.length;i+=3){
    const [a,b,d]=m.indices.slice(i,i+3).map(project),center=[Math.round((a[0]+b[0]+d[0])/3),Math.round((a[1]+b[1]+d[1])/3)],area=(b[0]-a[0])*(d[1]-a[1])-(b[1]-a[1])*(d[0]-a[0]);
    if(area < -1 && document.elementFromPoint(...center)?.closest('.semio-world-3d-host')) candidates.push({center,area,face:m.faceIds[i/3]});
  }
  candidates.sort((a,b)=>a.area-b.area);
  if(!candidates.length) throw new Error('No exposed projected face');
  window.__rayProbe=candidates[0];return JSON.stringify(candidates.slice(0,6));
})()`;
const ray = `(async()=>{
  const w=window.__w,canvas=w.host().querySelector('canvas'),rect=canvas.getBoundingClientRect(),candidate=window.__rayProbe.center;
  const resources=performance.getEntriesByType('resource').map(e=>e.name).filter(u=>/react-three.*fiber|events-e51d7528/i.test(u));
  let root;
  for(const url of resources){try{const mod=await import(url);root=(mod._roots??mod._)?.get?.(canvas);if(root)break}catch{}}
  if(!root) throw new Error('Fiber root unavailable; no ray verdict');
  const state=root.store.getState(),{pointer,camera,raycaster,internal}=state,previous=pointer.clone();
  const hits=point=>{pointer.set((point[0]-rect.x)/rect.width*2-1,-((point[1]-rect.y)/rect.height)*2+1);raycaster.setFromCamera(pointer,camera);return raycaster.intersectObjects(internal.interaction,true).map(i=>({type:i.object.type,face:i.faceIndex,distance:i.distance,handlers:Object.keys(i.object.__r3f?.handlers??{})}))};
  let continuousHits,roundedHits,candidateHits;
  try{continuousHits=hits([rect.x+rect.width/2,rect.y+rect.height/2]);roundedHits=hits(w.pt(0.5,0.5));candidateHits=hits(candidate)}finally{pointer.copy(previous);raycaster.setFromCamera(pointer,camera)}
  const witness={continuousCenter:[rect.x+rect.width/2,rect.y+rect.height/2],roundedCenter:w.pt(0.5,0.5),candidate,continuousHits,roundedHits,candidateHits};
  if(continuousHits.length || roundedHits.length) throw new Error('Center ray unexpectedly hit: '+JSON.stringify(witness));
  if(!candidateHits.some(hit=>hit.type==='Mesh' && hit.handlers.includes('onPointerMove'))) throw new Error('Candidate has no interactive mesh hit: '+JSON.stringify(witness));
  return JSON.stringify(witness);
})()`;
const h0 = { ...step('H0 '), js: `(async()=>{const h=window.__h;await h.actions();await h.click('Clear Selection');await h.wait(1500);return JSON.stringify(window.__w.sel())})()` };
const scenario = [
  world[0], step('W0 '), step('W0b '), step('X0 '), step('F0 '), step('F1 '), step('F1d '), step('F2 '), step('F3 '), step('F3b '), step('F4 '), step('F5 '), h0,
  { name: 'P1 project a post-cut triangle', js: project, settleMs: 300 },
  { name: 'P2 assert exact center and projected Fiber rays', js: ray, settleMs: 300 },
  { name: 'P3 prepare real pointer over projected triangle', js: `(()=>{const w=window.__w,p=window.__rayProbe.center;window.__hv=w.hover(w.free(0.9,0.1),p);return JSON.stringify({candidate:p,oldCenter:w.pt(0.5,0.5)})})()`, settleMs: 300 },
  { ...step('H1 '), name: 'P4 move pointer over projected triangle' },
  { ...step('H2 '), name: 'P5 observe exact beam hover' },
  { ...step('H3 '), name: 'P6 prepare pointer exit', js: `(()=>{const w=window.__w,p=window.__rayProbe.center;window.__hv=w.hover(p,w.free(0.97,0.03));return 'prepared'})()` },
  { ...step('H3b '), name: 'P7 move pointer away' },
  { ...step('H4 '), name: 'P8 observe hover clear' },
];
const dir = new URL('./🗑️generated/', import.meta.url);
await mkdir(dir, { recursive: true });
const name = `hover-after-cut-${randomUUID()}.json`;
await writeFile(new URL(name, dir), `${JSON.stringify(scenario, null, 2)}\n`, { flag: 'wx' });
console.log(`🗑️generated/${name}`);
