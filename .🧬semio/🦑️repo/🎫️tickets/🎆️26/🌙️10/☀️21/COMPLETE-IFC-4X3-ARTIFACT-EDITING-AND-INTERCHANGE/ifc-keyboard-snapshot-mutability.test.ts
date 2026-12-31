/** 🧪 Documents the source-mesh mutation ownership gap in the virtual candidate. */
import {expect,test} from 'bun:test';
import {resolve,dirname} from 'node:path';
import {plugin} from 'bun';
import {updates,appPath} from './ifc-keyboard-snapshot-overlay.ts';
import scenario from './ifc-keyboard-snapshot-mutability.json';
const map=updates();plugin({name:'ticket-snapshot-test',setup(builder){builder.onResolve({filter:/[.](?:ts|json)$/u},({path,resolveDir,importer})=>{const target=resolve(resolveDir??dirname(importer),path);if(map.has(target))return {path:target}});for(const [path,contents] of map){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');builder.onLoad({filter},()=>({contents,loader:path.endsWith('.json')?'json':'ts',resolveDir:dirname(path)}))}}});
const root=dirname(appPath),{drawPreview}=await import(root+'/render.ts'),{snapshotVertices}=await import(root+'/keyboard-snapshot.ts');
const drain=(g:any)=>{let r=g.next();while(!r.done)r=g.next();return r.value};
test('in-place mesh mutation after painting can make a copied vertex disagree with its displayed corner',()=>{const mesh={entityId:1n,positions:scenario.points.map(p=>[...p]),indices:[0,1,2]},context=new Proxy({miterLimit:10},{get:(target,key)=>Reflect.get(target,key)??(()=>{}),set:(target,key,value)=>Reflect.set(target,key,value)}),settings={view:{meshes:[mesh],center:[0,0,0],radius:1},camera:{yaw:0,pitch:0,zoom:1,panX:0,panY:0},width:100,height:100,pixelRatio:1,selected:'',surfaceEdges:false,retainSourceVertices:true,identify:()=>undefined},faces=drain(drawPreview(context as any,settings as any,false,p=>[...p]));const steps=snapshotVertices({...settings,faces},()=>true);expect(steps.next().done).toBe(false);mesh.positions[0]![0]=scenario.mutatedPoint[0]!;const result=drain(steps);expect(result.kind).toBe(scenario.expectedKind)});
