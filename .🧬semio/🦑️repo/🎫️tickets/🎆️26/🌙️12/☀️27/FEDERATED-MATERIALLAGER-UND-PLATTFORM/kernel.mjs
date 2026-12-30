import * as cad from '../../../../../../../✏️s/node_modules/brepjs/dist/brepjs.js'
import init from '../../../../../../../✏️s/node_modules/brepjs-opencascade/src/brepjs_single.js'
import {fileURLToPath} from 'node:url'
const oc=await init({locateFile:path=>fileURLToPath(new URL('../../../../../../../✏️s/node_modules/brepjs-opencascade/src/'+path,import.meta.url))})
cad.initFromOC(oc)
const b=cad.box(10,20,30,{at:[10,20,0]})
for(const [k,fn] of Object.entries({bounds:()=>cad.getBounds(b),valid:()=>cad.isValid(b),volume:()=>cad.measureVolume(b),mesh:()=>cad.mesh(b),edges:()=>cad.meshEdges(b),compound:()=>cad.compound([b]),brep:()=>cad.toBREP(b),step:()=>cad.exportSTEP(b),extrude:()=>cad.extrude(cad.unwrap(cad.face(cad.unwrap(cad.wireLoop([cad.line([0,0,0],[1,0,0]),cad.line([1,0,0],[0,1,0]),cad.line([0,1,0],[0,0,0])])))),[0,0,1])})){
 try{const r=fn(),v=r.value??r;console.log(k,r.ok,typeof v,v.constructor?.name,Object.keys(v).slice(0,12),JSON.stringify(v)?.slice(0,140))}catch(e){console.error(k,e.message?.slice(0,190))}
}
