import {resolve,dirname} from "node:path";
import {Box2,Vector2} from "three";
const root=resolve("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any"), base=resolve(root,"🧬️schema/🎬️scene/🎨️paint/📋️prepare/🎯️query"), suite=resolve(base,"🧪️tests/🔬️unit");
const {stock,owned}=await import(resolve(suite,"../../../../🧪️tests/🎟️funding/🟦️.ts"));
const {drawingArtifactFixture}=await import(resolve(root,"🧪️tests/🧫️fixtures/🟦️.ts"));
const rows=await import(resolve(root,"🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json"));
const {DocumentVectorJob}=await import(resolve(base,"../../../📋️prepare/🟦️.ts"));
const {ScenePaintJob,PreparedSceneCloseJob}=await import(resolve(base,"../🟦️.ts"));
const {PreparedRegionQueryJob}=await import(resolve(base,"../../🟦️.ts"));
const {PreparedScenePickJob}=await import(resolve(base,"🟦️.ts"));
const source=rows.default.find((row:any)=>row.name==="group full affine"),raw:any=structuredClone(source.document),template=raw.layers[0].children[0];
raw.layers=Array.from({length:625},(_,i)=>({...structuredClone(template),id:`grid-${i}`,name:`grid-${i}`,transform:{...template.transform,x:(i%25)*10,y:Math.floor(i/25)*10}}));
const doc=drawingArtifactFixture(raw);const vector=new DocumentVectorJob(owned(doc),{...source.limits,maxSourceBytes:1_000_000},source.algorithms);while(!vector.advance(4096,stock(4096)).done){}const v=vector.intoRetirement();while(!v.job.advance(4096,stock(4096)).done){}
const paint=new ScenePaintJob(v.output,.001,{maxNodes:1024,maxSegments:65536,maxPoints:262144,maxContours:65536,maxWork:1e9});while(!paint.advance(4096,stock(4096)).done){}const p=paint.intoRetirement();while(!p.job.advance(4096,stock(4096)).done){}const scene=p.output;
const identity={source:{instance:710034,base:"9007199254740993",generation:"18446744073709551615",revision:Array(32).fill(3)},build:"9007199254740993",flatness:.001};
const width=1024,tree:Array<number[]|null>=Array(2*width).fill(null);let buildWork=0;for(let i=0;i<625;i++){tree[width+i]=scene.geometry[i].bounds;buildWork++;}for(let i=width-1;i>0;i--){const a=tree[2*i],b=tree[2*i+1];tree[i]=a&&b?[Math.min(a[0],b[0]),Math.min(a[1],b[1]),Math.max(a[2],b[2]),Math.max(a[3],b[3])]:a??b;buildWork++;}
for(const point of [[-20,-20],[1,.5],[121,120.5]]){
 const oracle=Array.from({length:625},(_,i)=>new Box2(new Vector2((i%25)*10,Math.floor(i/25)*10),new Vector2((i%25)*10+2,Math.floor(i/25)*10+1)).containsPoint(new Vector2(...point))).lastIndexOf(true);
 const job=new PreparedScenePickJob(identity,{kind:"point",point,tolerance:0,requiredFlatness:.001},256);let progress;do{progress=job.advance(scene,identity,4096);}while(!progress.done);const result=job.result(identity)[0]??-1;
 let baseline=1;let reference=-1;for(let i=624;i>=0;i--){baseline++;const region=scene.geometry[i].paint.regions,q=new PreparedRegionQueryJob({...identity,entry:i},point,0,.001);let state;do{state=q.advance(region,{...identity,entry:i},4096);}while(!state.done);baseline+=state.work;if(q.result({...identity,entry:i})){reference=i;break;}}if(reference<0)baseline++;
 let visits=0,indexed=-1;const stack=[1];while(stack.length){const i=stack.pop()!,b=tree[i];visits++;if(!b||point[0]<b[0]||point[0]>b[2]||point[1]<b[1]||point[1]>b[3])continue;if(i>=width){indexed=i-width;break;}stack.push(2*i,2*i+1);}if(result!==oracle||result!==reference||result!==indexed)throw new Error(`query mismatch ${point}: ${result}, ${reference}, ${oracle}, ${indexed}`);console.log(JSON.stringify({shapes:625,point,result,baseline,optimized:progress.work,orderedTreeVisits:visits,orderedTreeBuildWork:buildWork,orderedTreeSlots:tree.length}));
}
const close=new PreparedSceneCloseJob(scene);while(!close.advance(4096,stock(4096)).done){}
