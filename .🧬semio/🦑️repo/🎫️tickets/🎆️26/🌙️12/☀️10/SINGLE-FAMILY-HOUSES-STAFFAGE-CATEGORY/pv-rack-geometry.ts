import {readFileSync} from 'node:fs';
import {Vector3} from 'three';
import {houseContext} from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts';
import {getHouseSite} from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts';
import {houseSun} from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌍️climate/☀️solar/🟦️.ts';
for(const [id,field] of [['courtyard-pool-house',0],['slope-cantilever-house',0],['garden-veranda-house',1]]){
 const raw=JSON.parse(readFileSync('🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/'+id+'/🔣️.json','utf8')).asset; const site=getHouseSite(id), sun=houseSun(site,{year:2026,month:3,day:21,hour:12}); const solids=houseContext(raw,3).solids;
 const p=solids.find(s=>s.id==='pv-roof-'+field+'-0'), q=solids.find(s=>s.id==='pv-roof-'+field+'-1'); const a=p.vertices.slice(0,4).map(v=>new Vector3(...v)),b=q.vertices.slice(0,4).map(v=>new Vector3(...v));const center=vs=>vs.reduce((s,v)=>s.add(v),new Vector3()).multiplyScalar(1/vs.length);const delta=center(b).sub(center(a));const axis=delta.clone().setY(0).normalize(); const ext=vs=>{const proj=vs.map(v=>v.dot(axis));return [Math.min(...proj),Math.max(...proj)]};const ea=ext(a),eb=ext(b);const span=a.map(v=>v.y);console.log(JSON.stringify({id,north:site.northAzimuth,sun,delta:delta.toArray(),gap:eb[0]-ea[1],verticalSpan:Math.max(...span)-Math.min(...span),panel:p.id,neighbor:q.id}));
}