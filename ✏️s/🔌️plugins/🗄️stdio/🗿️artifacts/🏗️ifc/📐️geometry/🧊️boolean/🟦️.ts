import{SolidValueWorkspace,type SolidValueReservation}from'./workspace.ts';
import{SolidArena}from'./arena.ts';
export type SolidPoint=[number,number,number];
export type SolidTriangle=[number,number,number];
export interface SolidMesh{vertices:SolidPoint[];triangles:SolidTriangle[];}
export interface SolidIndexedMesh{vertices:SolidPoint[];indices:number[];}
export interface SolidBooleanOptions{maxWork?:number;maxPolygons?:number;maxDepth?:number;maxIntermediateValues?:number;tick?:()=>void;progress?:(work:number,budget:number)=>boolean;}
const EPS=1e-9;
const fail=(reason:string):never=>{throw Error("boolean-"+reason);};
const add=(a:SolidPoint,b:SolidPoint):SolidPoint=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]];
const sub=(a:SolidPoint,b:SolidPoint):SolidPoint=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const mul=(a:SolidPoint,k:number):SolidPoint=>[a[0]*k,a[1]*k,a[2]*k];
const dot=(a:SolidPoint,b:SolidPoint):number=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const cross=(a:SolidPoint,b:SolidPoint):SolidPoint=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const distance=(a:SolidPoint,b:SolidPoint):number=>Math.hypot(...sub(a,b));
const edgeKey=(a:number,b:number):string=>a<b?a+":"+b:b+":"+a;
const row=(control:Control|undefined,make:()=>SolidPoint):SolidPoint=>control?.arena?control.arena.born(3,make):make();
const push=(control:Control|undefined,values:number[],value:number):void=>{if(control?.arena)control.arena.push(values,value);else values.push(value);};
const entry=<K,V>(control:Control|undefined,map:Map<K,V>,key:K,value:V,width:number):void=>{if(control?.arena)control.arena.entry(map,key,value,width);else map.set(key,value);};
const member=(control:Control|undefined,set:Set<number>,value:number):void=>{if(control?.arena)control.arena.member(set,value);else set.add(value);};
class Control{
 readonly workspace:SolidValueWorkspace;arena?:SolidArena;#work=0;#failed=false;#failure:unknown;#observing=false;readonly #budget:number;readonly #faces:number;readonly #depth:number;readonly #observer?:()=>void;readonly #progress?:(work:number,budget:number)=>boolean;
 constructor(options:SolidBooleanOptions){const maxIntermediateValues=options.maxIntermediateValues;if(maxIntermediateValues!==undefined&&(!Number.isSafeInteger(maxIntermediateValues)||maxIntermediateValues<1))fail("invalid-limits");this.workspace=new SolidValueWorkspace(maxIntermediateValues===undefined?20_000_000:maxIntermediateValues);const {maxWork,maxPolygons,maxDepth,tick,progress}=options;this.#budget=maxWork===undefined?2_000_000:maxWork;this.#faces=maxPolygons===undefined?200_000:maxPolygons;this.#depth=maxDepth===undefined?256:maxDepth;this.#observer=tick;this.#progress=progress;if([this.#budget,this.#faces,this.#depth].some(v=>!Number.isSafeInteger(v)||v<1))fail("invalid-limits");if(tick!==undefined&&typeof tick!=="function"||progress!==undefined&&typeof progress!=="function")fail("invalid-observer");}
 get work():number{return this.#work;}
 ensure():void{if(this.#failed)throw this.#failure;}
 record(error:unknown):void{if(!this.#failed){this.#failed=true;this.#failure=error;}}
 poison(error:unknown):never{this.record(error);throw this.#failure;}
 refuse(reason:string):never{return this.poison(Error("boolean-"+reason));}
 outside():void{if(this.#observing)this.refuse("session-reentrant");}
 tick(cost=1):void{this.ensure();if(cost>this.#budget-this.#work)this.refuse("work-limit");this.#work+=cost;const observer=this.#observer,progress=this.#progress;this.#observing=true;try{observer?.();if(progress?.(this.#work,this.#budget)===false)this.refuse("cancelled");}catch(error){this.poison(error);}finally{this.#observing=false;}this.ensure();}
 check(depth:number,count=0):void{this.ensure();if(depth>this.#depth)this.refuse("depth-limit");if(count>this.#faces)this.refuse("polygon-limit");}
}
interface Plane{normal:SolidPoint;w:number;}
interface Polygon{vertices:SolidPoint[];plane:Plane;}
const plane=(control:Control|undefined,normal:SolidPoint,w:number):Plane=>control?.arena?control.arena.born(1,()=>({normal,w})):({normal,w});
function* flipSteps(p:Polygon,control:Control):SolidSteps<Polygon>{const vertices:SolidPoint[]=[];for(let i=p.vertices.length-1;i>=0;i--){yield;vertices.push(p.vertices[i]);}return {vertices,plane:plane(control,row(control,()=>mul(p.plane.normal,-1)),-p.plane.w)};}
function polygon(vertices:SolidPoint[],control?:Control):Polygon{const normal=cross(sub(vertices[1],vertices[0]),sub(vertices[2],vertices[0])),length=Math.hypot(...normal);if(!(length>EPS*EPS))return fail("degenerate-triangle");const n=row(control,()=>mul(normal,1/length)),make=()=>({normal:n,w:dot(n,vertices[0])});return {vertices,plane:control?.arena?control.arena.born(1,make):make()};}
function* splitSteps(plane:Plane,p:Polygon,cf:Polygon[],cb:Polygon[],front:Polygon[],back:Polygon[],control:Control):SolidSteps{
 let kind=0;const types:number[]=[];for(const v of p.vertices){yield;const t=dot(plane.normal,v)-plane.w,type=t< -EPS?2:t>EPS?1:0;kind|=type;push(control,types,type);}
 if(kind===0){const out=dot(plane.normal,p.plane.normal)>0?cf:cb;control.check(0,out.length+1);out.push(p);return;}if(kind===1){control.check(0,front.length+1);front.push(p);return;}if(kind===2){control.check(0,back.length+1);back.push(p);return;}
 const f:SolidPoint[]=[],b:SolidPoint[]=[];for(let i=0;i<p.vertices.length;i++){yield;const j=(i+1)%p.vertices.length,vi=p.vertices[i],vj=p.vertices[j],ti=types[i],tj=types[j];if(ti!==2)f.push(vi);if(ti!==1)b.push(vi);if((ti|tj)===3){const d=sub(vj,vi),t=(plane.w-dot(plane.normal,vi))/dot(plane.normal,d);if(!Number.isFinite(t)||t< -EPS||t>1+EPS)fail("ill-conditioned-intersection");const v=row(control,()=>add(vi,mul(d,Math.max(0,Math.min(1,t)))));f.push(v);b.push(v);}}
 const emit=function*(vertices:SolidPoint[],out:Polygon[]):SolidSteps{const clean:SolidPoint[]=[];for(const v of vertices){yield;if(!clean.length||distance(v,clean[clean.length-1])>EPS)clean.push(v);}if(clean.length>1&&distance(clean[0],clean[clean.length-1])<=EPS)clean.pop();if(clean.length>=3){control.check(0,out.length+1);out.push({vertices:clean,plane:p.plane});}};yield* emit(f,front);yield* emit(b,back);
}
class Node{
 plane?:Plane;polygons:Polygon[]=[];front?:Node;back?:Node;
 readonly control:Control;
 constructor(control:Control){this.control=control;}
 *buildSteps(polygons:Polygon[]):SolidSteps{const pending:{node:Node;polygons:Polygon[];depth:number}[]=[{node:this,polygons,depth:0}];while(pending.length){yield;const {node,polygons,depth}=pending.pop()!;this.control.check(depth,polygons.length);if(!polygons.length)continue;node.plane??=polygons[0].plane;const f:Polygon[]=[],b:Polygon[]=[];for(const p of polygons){yield;yield* splitSteps(node.plane,p,node.polygons,node.polygons,f,b,this.control);}this.control.check(depth,node.polygons.length);if(b.length){node.back??=new Node(this.control);pending.push({node:node.back,polygons:b,depth:depth+1});}if(f.length){node.front??=new Node(this.control);pending.push({node:node.front,polygons:f,depth:depth+1});}}}
 *invertSteps():SolidSteps{const pending:{node:Node;depth:number}[]=[{node:this,depth:0}];while(pending.length){yield;const {node,depth}=pending.pop()!;this.control.check(depth);const flipped:Polygon[]=[];for(const p of node.polygons){yield;flipped.push(yield* flipSteps(p,this.control));}node.polygons=flipped;if(node.plane)node.plane=plane(this.control,row(this.control,()=>mul(node.plane!.normal,-1)),-node.plane.w);const front=node.front,back=node.back;node.front=back;node.back=front;if(back)pending.push({node:back,depth:depth+1});if(front)pending.push({node:front,depth:depth+1});}}
 *clipPolygonsSteps(polygons:Polygon[]):SolidSteps<Polygon[]>{type Frame={node:Node;polygons:Polygon[];depth:number;stage:number;f:Polygon[];b:Polygon[]};const pending:Frame[]=[{node:this,polygons,depth:0,stage:0,f:[],b:[]}];let result:Polygon[]=[];while(pending.length){yield;const frame=pending[pending.length-1],{node,depth}=frame;if(frame.stage===0){this.control.check(depth,frame.polygons.length);if(!node.plane){result=[];for(const p of frame.polygons){yield;result.push(p);}pending.pop();continue;}for(const p of frame.polygons){yield;yield* splitSteps(node.plane,p,frame.f,frame.b,frame.f,frame.b,this.control);}frame.stage=1;if(node.front){pending.push({node:node.front,polygons:frame.f,depth:depth+1,stage:0,f:[],b:[]});continue;}}else if(frame.stage===1&&node.front)frame.f=result;if(frame.stage===1){frame.stage=2;if(node.back){pending.push({node:node.back,polygons:frame.b,depth:depth+1,stage:0,f:[],b:[]});continue;}frame.b=[];}else if(frame.stage===2&&node.back)frame.b=result;result=frame.f;for(const p of frame.b){yield;this.control.check(0,result.length+1);result.push(p);}pending.pop();}return result;}
 *clipToSteps(other:Node):SolidSteps{const pending:{node:Node;depth:number}[]=[{node:this,depth:0}];while(pending.length){yield;const {node,depth}=pending.pop()!;this.control.check(depth);node.polygons=yield* other.clipPolygonsSteps(node.polygons);if(node.back)pending.push({node:node.back,depth:depth+1});if(node.front)pending.push({node:node.front,depth:depth+1});}}
 *allSteps():SolidSteps<Polygon[]>{const pending:{node:Node;depth:number}[]=[{node:this,depth:0}],result:Polygon[]=[];while(pending.length){yield;const {node,depth}=pending.pop()!;this.control.check(depth);for(const p of node.polygons){yield;this.control.check(0,result.length+1);result.push(p);}if(node.back)pending.push({node:node.back,depth:depth+1});if(node.front)pending.push({node:node.front,depth:depth+1});}return result;}
}
class Weld{
 readonly control?:Control;
 constructor(control?:Control){this.control=control;}
 readonly vertices:SolidPoint[]=[];readonly cells=new Map<string,number[]>();
 *addSteps(point:SolidPoint):SolidSteps<number>{yield;if(!point.every(Number.isFinite))return fail("nonfinite-vertex");const cell=point.map(v=>Math.floor(v/EPS));for(let x=-1;x<=1;x++)for(let y=-1;y<=1;y++)for(let z=-1;z<=1;z++){yield;const values=this.cells.get([cell[0]+x,cell[1]+y,cell[2]+z].join(","));if(values)for(const index of values){yield;if(distance(point,this.vertices[index])<=EPS)return index;}}const key=cell.join(","),index=this.vertices.length;this.vertices.push(point);const values=this.cells.get(key)??[];push(this.control,values,index);this.cells.set(key,values);return index;}
}

/** 🧶️ A bounded private solid traversal; only its terminal value publishes a mesh. */
export type SolidSteps<T=void>=Generator<void,T,void>;
function drainSolidSteps<T>(steps:SolidSteps<T>):T{try{for(;;){const step=steps.next();if(step.done)return step.value;}}finally{steps.return(undefined as T);}}
function* controlledSteps<T>(steps:SolidSteps<T>,control:Control):SolidSteps<T>{try{control.tick(0);yield;for(;;){control.ensure();const step=steps.next();if(step.done){control.tick(0);return step.value;}control.tick();yield;}}finally{steps.return(undefined as T);}}
function* sortSolidSteps<T>(rows:T[],compare:(a:T,b:T)=>number):SolidSteps{
 let source=rows,target:T[]=[];for(let width=1;width<rows.length;width*=2){for(let start=0;start<rows.length;start+=width*2){const middle=Math.min(start+width,rows.length),end=Math.min(start+width*2,rows.length);let left=start,right=middle;for(let at=start;at<end;at++){yield;target[at]=left<middle&&(right>=end||compare(source[left],source[right])<=0)?source[left++]:source[right++];}}[source,target]=[target,source];}if(source!==rows)for(let at=0;at<rows.length;at++){yield;rows[at]=source[at];}
}
class VertexIndex{
 readonly axes:{value:number;id:number}[][]=[[],[],[]];
 readonly vertices:SolidPoint[];readonly control?:Control;
 private constructor(vertices:SolidPoint[],control?:Control){this.vertices=vertices;this.control=control;}
 static *buildSteps(vertices:SolidPoint[],control?:Control):SolidSteps<VertexIndex>{const index=new VertexIndex(vertices,control);for(let axis=0;axis<3;axis++){for(let id=0;id<vertices.length;id++){yield;index.axes[axis].push(control?.arena?control.arena.born(2,()=>({value:vertices[id][axis],id})):({value:vertices[id][axis],id}));}yield* sortSolidSteps(index.axes[axis],(a,b)=>a.value-b.value);}return index;}
 *candidateSteps(a:SolidPoint,b:SolidPoint):SolidSteps<number[]>{let best:{axis:number;low:number;high:number}|undefined;for(let axis=0;axis<3;axis++){const rows=this.axes[axis],lo=Math.min(a[axis],b[axis])-EPS,hi=Math.max(a[axis],b[axis])+EPS,find=function*(value:number,upper:boolean):SolidSteps<number>{let low=0,high=rows.length;while(low<high){yield;const mid=(low+high)>>>1;if(upper?rows[mid].value<=value:rows[mid].value<value)low=mid+1;else high=mid;}return low;},low=yield* find(lo,false),high=yield* find(hi,true);if(!best||high-low<best.high-best.low)best={axis,low,high};}const result:number[]=[];for(let at=best!.low;at<best!.high;at++){yield;const id=this.axes[best!.axis][at].id,p=this.vertices[id];if([0,1,2].every(axis=>p[axis]>=Math.min(a[axis],b[axis])-EPS&&p[axis]<=Math.max(a[axis],b[axis])+EPS))push(this.control,result,id);}return result;}
}
function* boundsSteps(mesh:SolidMesh):SolidSteps<[SolidPoint,SolidPoint]|undefined>{let result:[SolidPoint,SolidPoint]|undefined;for(const p of mesh.vertices){yield;const x=p[0],y=p[1],z=p[2];if(p.length!==3||![x,y,z].every(Number.isFinite))fail("nonfinite-vertex");const point:SolidPoint=[x,y,z];if(!result)result=[[x,y,z],[x,y,z]];else for(let axis=0;axis<3;axis++){result[0][axis]=Math.min(result[0][axis],point[axis]);result[1][axis]=Math.max(result[1][axis],point[axis]);}}return result;}
function* normalizedSteps(mesh:SolidMesh,origin:SolidPoint,extent:number,control:Control):SolidSteps<SolidMesh>{const weld=new Weld(control),indices:number[]=[],triangles:SolidTriangle[]=[];for(const p of mesh.vertices){yield;const x=p[0],y=p[1],z=p[2];if(p.length!==3||![x,y,z].every(Number.isFinite))fail("nonfinite-vertex");push(control,indices,yield* weld.addSteps(row(control,()=>[(x-origin[0])*(1/extent),(y-origin[1])*(1/extent),(z-origin[2])*(1/extent)])));}for(const ids of mesh.triangles){yield;const a=ids[0],b=ids[1],c=ids[2];if(ids.length!==3||[a,b,c].some(i=>!Number.isSafeInteger(i)||i<0||i>=indices.length))fail("invalid-triangle-index");triangles.push(row(control,()=>[indices[a],indices[b],indices[c]]));}return {vertices:weld.vertices,triangles};}
function onSegment(p:SolidPoint,a:SolidPoint,b:SolidPoint):boolean{const d=sub(b,a),length=dot(d,d);if(length<=EPS*EPS)return false;const t=dot(sub(p,a),d)/length;return t>EPS&&t<1-EPS&&distance(p,add(a,mul(d,t)))<=EPS;}
function* selfIntersectionsSteps(mesh:SolidMesh,control?:Control,ownedPreview=false):SolidSteps{
 const rows:{ids:SolidTriangle;p:SolidPoint[];normal:SolidPoint;low:number[];high:number[];ordinal?:number}[]=[];
 const adaptive=ownedPreview&&!control&&mesh.triangles.length>=256&&mesh.triangles.length<=100000;
 const lows=[Infinity,Infinity,Infinity],highs=[-Infinity,-Infinity,-Infinity],spans=[0,0,0];
 for(const ids of mesh.triangles){
  yield;
  const p=ids.map(i=>mesh.vertices[i]),normal=polygon(p,control).plane.normal;
  const low=row(control,()=>[0,1,2].map(axis=>Math.min(...p.map(v=>v[axis]))) as SolidPoint);
  const high=row(control,()=>[0,1,2].map(axis=>Math.max(...p.map(v=>v[axis]))) as SolidPoint);
  if(adaptive){
   for(let axis=0;axis<3;axis++){
    lows[axis]=Math.min(lows[axis],low[axis]);
    highs[axis]=Math.max(highs[axis],high[axis]);
    spans[axis]+=high[axis]-low[axis]+2*EPS;
   }
   rows.push({ids,p,normal,low,high,ordinal:rows.length});
  }else rows.push({ids,p,normal,low,high});
 }
 let axis=0;
 if(adaptive){
  const scores=spans.map((span,i)=>(highs[i]-lows[i])/span);
  for(let i=1;i<3;i++)if(Number.isFinite(scores[i])&&scores[i]>scores[axis]*1.25)axis=i;
 }
 yield* sortSolidSteps(rows,(a,b)=>a.low[axis]-b.low[axis]);
 const within=(p:SolidPoint,t:SolidPoint[],normal:SolidPoint):boolean=>[0,1,2].every(i=>dot(cross(sub(t[(i+1)%3],t[i]),sub(p,t[i])),normal)>=-EPS);
 for(let i=0;i<rows.length;i++){
  yield;
  const left=rows[i];
  for(let j=i+1;j<rows.length;j++){
  const right=rows[j];
  if(axis===0?right.low[0]>left.high[0]+EPS:right.low[axis]-EPS>left.high[axis])break;
  yield;
  const reversed=axis!==0&&(right.low[0]<left.low[0]||right.low[0]===left.low[0]&&right.ordinal!<left.ordinal!);
  const a=reversed?right:left,b=reversed?left:right;
  if(axis!==0&&b.low[0]>a.high[0]+EPS)continue;
if([1,2].some(axis=>a.high[axis]<b.low[axis]-EPS||b.high[axis]<a.low[axis]-EPS))continue;const common=row(control,()=>a.ids.filter(id=>b.ids.includes(id)) as SolidPoint) as number[],ad=b.p.map(p=>dot(a.normal,sub(p,a.p[0]))),bd=a.p.map(p=>dot(b.normal,sub(p,b.p[0])));if(ad.every(v=>v>EPS)||ad.every(v=>v< -EPS)||bd.every(v=>v>EPS)||bd.every(v=>v< -EPS))continue;
  if(common.length===1){const other=b.p.filter((_,k)=>b.ids[k]!==common[0]),distance=ad.filter((_,k)=>b.ids[k]!==common[0]);if(other.length===2&&(distance.every(v=>v>0)||distance.every(v=>v<0))&&Math.min(...distance.map(Math.abs))<32*EPS&&exactSharedVertexSeparation(a.p,other))continue;}
  if(ad.every(v=>Math.abs(v)<=EPS)&&bd.every(v=>Math.abs(v)<=EPS)){
   let axis=0;for(let k=1;k<3;k++)if(Math.abs(a.normal[k])>Math.abs(a.normal[axis]))axis=k;const uv=(p:SolidPoint):[number,number]=>[p[(axis+1)%3],p[(axis+2)%3]],side=(u:number[],v:number[],p:number[]):number=>(v[0]-u[0])*(p[1]-u[1])-(v[1]-u[1])*(p[0]-u[0]),inside=(p:SolidPoint,t:SolidPoint[]):boolean=>{const q=uv(p),s=t.map((v,k)=>side(uv(v),uv(t[(k+1)%3]),q));return s.every(v=>v>EPS*EPS)||s.every(v=>v< -EPS*EPS);};
   const ca=mul(add(add(a.p[0],a.p[1]),a.p[2]),1/3),cb=mul(add(add(b.p[0],b.p[1]),b.p[2]),1/3);if(a.p.some(p=>inside(p,b.p))||b.p.some(p=>inside(p,a.p))||inside(ca,b.p)||inside(cb,a.p))fail("self-intersecting-solid");
   for(let x=0;x<3;x++)for(let y=0;y<3;y++){yield;const p=uv(a.p[x]),q=uv(a.p[(x+1)%3]),r=uv(b.p[y]),s=uv(b.p[(y+1)%3]),u=side(p,q,r),v=side(p,q,s),w=side(r,s,p),z=side(r,s,q);if((u>EPS*EPS&&v< -EPS*EPS||u< -EPS*EPS&&v>EPS*EPS)&&(w>EPS*EPS&&z< -EPS*EPS||w< -EPS*EPS&&z>EPS*EPS))fail("self-intersecting-solid");}
  }else{
   const intersect=function*(t:typeof a,other:typeof a):SolidSteps{for(let edge=0;edge<3;edge++){yield;const p=t.p[edge],q=t.p[(edge+1)%3],dp=dot(other.normal,sub(p,other.p[0])),dq=dot(other.normal,sub(q,other.p[0]));if(Math.abs(dp)<=EPS&&Math.abs(dq)<=EPS||dp>EPS&&dq>EPS||dp< -EPS&&dq< -EPS)continue;const denominator=dp-dq;if(Math.abs(denominator)<=EPS*EPS)continue;const value=dp/denominator;if(value< -EPS||value>1+EPS)continue;const hit=add(p,mul(sub(q,p),value));if(!within(hit,other.p,other.normal))continue;if(common.some(id=>distance(hit,mesh.vertices[id])<=4*EPS))continue;if(common.length===2&&onSegment(hit,mesh.vertices[common[0]],mesh.vertices[common[1]]))continue;fail("self-intersecting-solid");}};yield* intersect(a,b);yield* intersect(b,a);
  }
 }}
}
function* shellWindingSteps(mesh:SolidMesh,owners:Map<string,{count:number;direction:number;owners:number[]}>,control?:Control):SolidSteps{
 const adjacency:number[][]=[];for(let id=0;id<mesh.triangles.length;id++){yield;adjacency.push([]);}for(const edge of owners.values()){yield;push(control,adjacency[edge.owners[0]],edge.owners[1]);push(control,adjacency[edge.owners[1]],edge.owners[0]);}const seen=new Set<number>(),components:number[][]=[];for(let i=0;i<mesh.triangles.length;i++){yield;if(seen.has(i))continue;const todo:number[]=[],component:number[]=[];push(control,todo,i);while(todo.length){yield;const id=todo.pop()!;if(seen.has(id))continue;member(control,seen,id);push(control,component,id);for(const n of adjacency[id])if(!seen.has(n))push(control,todo,n);}components.push(component);}
 const inside=function*(point:SolidPoint,component:number[]):SolidSteps<boolean>{let angle=0;for(const id of component){yield;const vectors=mesh.triangles[id].map(i=>{const v=sub(mesh.vertices[i],point),length=Math.hypot(...v);if(length<=EPS)fail("ambiguous-shell-nesting");return mul(v,1/length);}),[a,b,c]=vectors;angle+=2*Math.atan2(dot(a,cross(b,c)),1+dot(a,b)+dot(b,c)+dot(c,a));}const absolute=Math.abs(angle);if(Math.min(absolute,Math.abs(absolute-4*Math.PI))>1e-5)fail("ambiguous-shell-nesting");return absolute>2*Math.PI;};
 for(let i=0;i<components.length;i++){yield;const point=mesh.vertices[mesh.triangles[components[i][0]][0]];let depth=0;for(let j=0;j<components.length;j++){yield;if(i!==j&&(yield* inside(point,components[j])))depth++;}let value=0;for(const id of components[i]){yield;const[a,b,c]=mesh.triangles[id].map(index=>mesh.vertices[index]);value+=dot(a,cross(b,c))/6;}if(Math.abs(value)<=EPS*EPS*EPS||Math.sign(value)!==(depth%2===0?1:-1))fail("invalid-shell-winding");}
}
/** 🔺️ Validate normalized finite triangle inputs independently of intersections, manifoldness or closure. */
function* triangleMeshSteps(mesh:SolidMesh,control?:Control):SolidSteps{yield;for(const point of mesh.vertices){yield;if(point.length!==3||!point.every(Number.isFinite))fail("nonfinite-vertex");}for(const ids of mesh.triangles){yield;if(ids.length!==3||ids.some(id=>!Number.isSafeInteger(id)||id<0||id>=mesh.vertices.length))fail("invalid-triangle-index");if(new Set(ids).size!==3)fail("degenerate-triangle");polygon(ids.map(id=>mesh.vertices[id]),control);}}
/** 🪟️ Validate normalized finite triangle surfaces without imposing solid closure or enclosed volume. */
export function* validateSurfaceMeshSteps(mesh:SolidMesh):SolidSteps{yield* triangleMeshSteps(mesh);yield* selfIntersectionsSteps(mesh);}
/** 🛡️ Validate normalized finite oriented solid topology with bounded source traversal steps. */
function* solidMeshSteps(mesh:SolidMesh,control?:Control,ownedPreview=false):SolidSteps{
 yield* triangleMeshSteps(mesh,control);if(!mesh.triangles.length)return;const edges=new Map<string,{count:number;direction:number;owners:number[]}>(),links=new Map<number,Map<number,number[]>>();
 for(const [triangle,ids] of mesh.triangles.entries()){yield;for(let i=0;i<3;i++){yield;const a=ids[i],b=ids[(i+1)%3],key=edgeKey(a,b),e=edges.get(key)??{count:0,direction:0,owners:[]};if(!edges.has(key)&&control?.arena)control.arena.born(2,()=>e);e.count++;push(control,e.owners,triangle);e.direction+=a<b?1:-1;edges.set(key,e);const link=links.get(a)??new Map<number,number[]>(),u=ids[(i+1)%3],v=ids[(i+2)%3],forward=link.get(u)??[],backward=link.get(v)??[];push(control,forward,v);push(control,backward,u);entry(control,link,u,forward,1);entry(control,link,v,backward,1);entry(control,links,a,link,1);}}
 for(const e of edges.values()){yield;if(e.count!==2||e.direction!==0)fail("operand-not-closed-manifold");}
 for(const link of links.values()){yield;for(const neighbors of link.values()){yield;if(neighbors.length!==2)fail("nonmanifold-vertex-link");}const todo:number[]=[],seen=new Set<number>();push(control,todo,link.keys().next().value!);while(todo.length){yield;const id=todo.pop()!;if(seen.has(id))continue;member(control,seen,id);for(const n of link.get(id)!)if(!seen.has(n))push(control,todo,n);}if(seen.size!==link.size)fail("nonmanifold-vertex-link");}
 const index=yield* VertexIndex.buildSteps(mesh.vertices,control);for(const key of edges.keys()){yield;const[a,b]=key.split(":").map(Number);for(const i of yield* index.candidateSteps(mesh.vertices[a],mesh.vertices[b])){yield;if(i!==a&&i!==b&&onSegment(mesh.vertices[i],mesh.vertices[a],mesh.vertices[b]))fail("nonconforming-edge-vertex");}}
 yield* selfIntersectionsSteps(mesh,control,ownedPreview);yield* shellWindingSteps(mesh,edges,control);let value=0;for(const ids of mesh.triangles){yield;const[a,b,c]=ids.map(id=>mesh.vertices[id]);value+=dot(a,cross(b,c))/6;}if(!(value>EPS*EPS*EPS))fail("invalid-solid-winding-or-volume");
}
/** 🔺️ Validate finite triangle source rows without minting a kernel ownership lease. */
export function* validateTriangleMeshSteps(mesh:SolidMesh):SolidSteps{yield* triangleMeshSteps(mesh);}
/** 🛡️ Validate solid topology through the same private traversal. */
export function* validateSolidMeshSteps(mesh:SolidMesh):SolidSteps{yield* solidMeshSteps(mesh);}
/** 🔎 Validates freshly built IFC preview topology that has not escaped its creator. */
export function* validateOwnedIfcPreviewSolidSteps(mesh:SolidMesh):SolidSteps{yield* solidMeshSteps(mesh,undefined,true);}
function* validationSteps(mesh:SolidMesh,control:Control):SolidSteps{const parent=control.arena,arena=new SolidArena(control.workspace);control.arena=arena;try{yield* solidMeshSteps(mesh,control);}finally{control.arena=parent;arena.close();}}
function* admitSteps(mesh:SolidMesh,control:Control):SolidSteps{yield;for(const point of mesh.vertices){yield;if(point.length!==3)fail("nonfinite-vertex");control.arena?.borrow(point,3);}for(const ids of mesh.triangles){yield;if(ids.length!==3)fail("invalid-triangle-index");control.arena?.borrow(ids,3);}control.check(0,mesh.triangles.length);if(!mesh.triangles.length){if(mesh.vertices.length)yield* boundsSteps(mesh);return;}const b=(yield* boundsSteps(mesh))??fail("missing-vertices"),origin=b[0],extent=Math.max(...sub(b[1],b[0]));if(!(extent>0)||!Number.isFinite(extent))fail("coordinate-range");const parent=control.arena,arena=new SolidArena(control.workspace);control.arena=arena;try{yield* solidMeshSteps(yield* normalizedSteps(mesh,origin,extent,control),control);}finally{control.arena=parent;arena.close();}}
function* outputSteps(polygons:Polygon[],control:Control):SolidSteps<SolidMesh>{
 const weld=new Weld(control),rings:number[][]=[],planes:Plane[]=[];for(const p of polygons){yield;const indices:number[]=[];for(const v of p.vertices){yield;const id=yield* weld.addSteps(v);if(!indices.length||id!==indices[indices.length-1])push(control,indices,id);}if(indices.length>1&&indices[0]===indices[indices.length-1])indices.pop();if(indices.length>=3){rings.push(indices);planes.push(p.plane);}}
 const index=yield* VertexIndex.buildSteps(weld.vertices,control),triangles:SolidTriangle[]=[];for(let r=0;r<rings.length;r++){yield;const source=rings[r],ring:number[]=[];for(let i=0;i<source.length;i++){yield;const a=source[i],b=source[(i+1)%source.length],u=weld.vertices[a],v=weld.vertices[b],d=sub(v,u),length=dot(d,d),inside:{id:number;t:number}[]=[];push(control,ring,a);for(const id of yield* index.candidateSteps(u,v)){yield;if(id===a||id===b)continue;const p=weld.vertices[id],t=dot(sub(p,u),d)/length;if(t>EPS&&t<1-EPS&&distance(p,add(u,mul(d,t)))<=EPS)inside.push(control.arena?control.arena.born(2,()=>({id,t})):({id,t}));}yield* sortSolidSteps(inside,(a,b)=>a.t-b.t);for(const p of inside){yield;push(control,ring,p.id);}}
  let guard=0;while(ring.length>3){yield;let found=false;for(let i=0;i<ring.length;i++){yield;const ia=ring[(i+ring.length-1)%ring.length],ib=ring[i],ic=ring[(i+1)%ring.length],a=weld.vertices[ia],b=weld.vertices[ib],c=weld.vertices[ic],normal=planes[r].normal;if(dot(cross(sub(b,a),sub(c,b)),normal)<=EPS*Math.max(distance(a,b),distance(b,c),distance(a,c)))continue;let blocked=false;for(const id of ring){yield;if(id===ia||id===ib||id===ic)continue;const p=weld.vertices[id];if(dot(cross(sub(b,a),sub(p,a)),normal)>=-EPS*EPS&&dot(cross(sub(c,b),sub(p,b)),normal)>=-EPS*EPS&&dot(cross(sub(a,c),sub(p,c)),normal)>=-EPS*EPS){blocked=true;break;}}if(blocked)continue;control.check(0,triangles.length+1);triangles.push(row(control,()=>[ia,ib,ic]));for(let j=i;j+1<ring.length;j++){yield;ring[j]=ring[j+1];}ring.pop();found=true;break;}if(!found){let area=0,perimeter=0;const origin=weld.vertices[ring[0]];for(let i=0;i<ring.length;i++){yield;const a=weld.vertices[ring[i]],b=weld.vertices[ring[(i+1)%ring.length]];area+=dot(cross(sub(a,origin),sub(b,origin)),planes[r].normal);perimeter+=distance(a,b);}if(Math.abs(area)<=EPS*perimeter){ring.length=0;break;}fail("conforming-triangulation-failed");}if(++guard>source.length+weld.vertices.length)fail("conforming-triangulation-failed");}
  if(ring.length===3){const[a,b,c]=ring.map(i=>weld.vertices[i]),u=sub(b,a),v=sub(c,a);if(Math.hypot(...cross(u,v))>EPS*Math.max(Math.hypot(...u),Math.hypot(...v))){control.check(0,triangles.length+1);triangles.push(ring as SolidTriangle);}}
 }
 for(let cursor=0;cursor<triangles.length;){yield;const triangle=triangles[cursor];let split=false;for(let edge=0;edge<3&&!split;edge++){yield;const a=triangle[edge],b=triangle[(edge+1)%3],c=triangle[(edge+2)%3];for(const id of yield* index.candidateSteps(weld.vertices[a],weld.vertices[b])){yield;if(id===a||id===b||id===c||!onSegment(weld.vertices[id],weld.vertices[a],weld.vertices[b]))continue;control.check(0,triangles.length+1);triangles[cursor]=row(control,()=>[a,id,c]);triangles.push(row(control,()=>[id,b,c]));split=true;break;}}if(!split)cursor++;}
 const used=new Set<number>(),vertices:SolidPoint[]=[],remap=new Map<number,number>();for(const row of triangles){yield;for(const id of row)member(control,used,id);}for(const id of used){yield;entry(control,remap,id,vertices.length,2);vertices.push(weld.vertices[id]);}const mapped:SolidTriangle[]=[];for(const ids of triangles){yield;mapped.push(row(control,()=>ids.map(i=>remap.get(i)!) as SolidTriangle));}const mesh={vertices,triangles:mapped};yield* validationSteps(mesh,control);return mesh;
}
function* copyMeshSteps(mesh:SolidMesh,control:Control):SolidSteps<SolidMesh>{yield;const vertices:SolidPoint[]=[],triangles:SolidTriangle[]=[];control.check(0,mesh.triangles.length);for(const p of mesh.vertices){yield;const x=p[0],y=p[1],z=p[2];if(p.length!==3||![x,y,z].every(Number.isFinite))fail("nonfinite-vertex");control.arena?.borrow(p,3);vertices.push(row(control,()=>[x,y,z]));}for(const ids of mesh.triangles){yield;const a=ids[0],b=ids[1],c=ids[2];if(ids.length!==3||[a,b,c].some(i=>!Number.isSafeInteger(i)||i<0||i>=vertices.length))fail("invalid-triangle-index");control.arena?.borrow(ids,3);triangles.push(row(control,()=>[a,b,c]));}const result={vertices,triangles};yield* admitSteps(result,control);return result;}
function* polygonsSteps(mesh:SolidMesh,control:Control):SolidSteps<Polygon[]>{const result:Polygon[]=[];for(const row of mesh.triangles){yield;result.push(polygon(row.map(i=>mesh.vertices[i]),control));}return result;}
export type SolidBooleanOperation = "difference" | "union" | "intersection";
export interface SolidOwnedMesh{readonly vertexCount:number;readonly triangleCount:number;}
/** 🏗️ Closed source construction consumes one original prepaid backing reservation. */
export interface SolidMeshBuilder{point(index:number,x:number,y:number,z:number):void;triangle(index:number,a:number,b:number,c:number):void;seal():SolidOwnedMesh;close():void;}
interface OwnedMesh{mesh:SolidMesh;lease:SolidValueReservation;}
/** 🧬🧊 One captured cumulative evaluation owns source, kernel and completed output capacity. */
export class SolidBooleanEvaluation{
 readonly #control:Control;readonly #owned=new Map<SolidOwnedMesh,OwnedMesh>();#active?:object;#builder?:object;#closed=false;
 constructor(options:SolidBooleanOptions={}){this.#control=new Control(options);}
 get work():number{return this.#control.work;}
 get usedValues():number{return this.#control.workspace.used;}
 get peakValues():number{return this.#control.workspace.peak;}
 #prepare(builder=false):void{this.#control.outside();this.#control.ensure();if(this.#closed)this.#control.refuse("session-closed");if(this.#active||!builder&&this.#builder)this.#control.refuse("session-active");}
 #idle():void{this.#control.outside();if(this.#active||this.#builder)this.#control.refuse("session-active");}
 #handle(mesh:SolidMesh,lease:SolidValueReservation):SolidOwnedMesh{const handle=Object.freeze({vertexCount:mesh.vertices.length,triangleCount:mesh.triangles.length});this.#owned.set(handle,{mesh,lease});return handle;}
 #mesh(handle:SolidOwnedMesh):OwnedMesh{return this.#owned.get(handle)??this.#control.refuse("owned-mesh");}
 checkpoint():void{this.#prepare(true);this.#control.tick();}
 meshBuilder(vertexCount:number,triangleCount:number):SolidMeshBuilder{
  this.#prepare();if(!Number.isSafeInteger(vertexCount)||vertexCount<0||vertexCount>0xffff_ffff||!Number.isSafeInteger(triangleCount)||triangleCount<0||triangleCount>0xffff_ffff||!Number.isSafeInteger(3*(vertexCount+triangleCount)))this.#control.refuse('owned-mesh');
  let lease:SolidValueReservation;try{lease=this.#control.workspace.reserve(3*(vertexCount+triangleCount));}catch(error){return this.#control.poison(error);}const token={};let vertices:SolidPoint[]|undefined=[],triangles:SolidTriangle[]|undefined=[],points=0,faces=0,closed=false;this.#builder=token;
  const ready=()=>{this.#prepare(true);if(closed||this.#builder!==token)this.#control.refuse('owned-mesh');},index=(value:number,count:number,rows:unknown[])=>{if(!Number.isSafeInteger(value)||value<0||value>=count||Object.hasOwn(rows,value))this.#control.refuse('owned-mesh');};
  return Object.freeze({
   point:(at:number,x:number,y:number,z:number)=>{ready();index(at,vertexCount,vertices!);if(!Number.isFinite(x)||!Number.isFinite(y)||!Number.isFinite(z))this.#control.refuse('owned-mesh');this.#control.tick();vertices![at]=[x,y,z];points++;},
   triangle:(at:number,a:number,b:number,c:number)=>{ready();index(at,triangleCount,triangles!);if(![a,b,c].every(value=>Number.isSafeInteger(value)&&value>=0&&value<vertexCount))this.#control.refuse('owned-mesh');this.#control.tick();triangles![at]=[a,b,c];faces++;},
   seal:()=>{ready();if(points!==vertexCount||faces!==triangleCount)this.#control.refuse('owned-mesh');this.#control.tick();const handle=this.#handle({vertices:vertices!,triangles:triangles!},lease);vertices=undefined;triangles=undefined;closed=true;this.#builder=undefined;return handle;},
   close:()=>{this.#control.outside();if(closed)return;closed=true;if(this.#builder===token)this.#builder=undefined;this.#control.workspace.release(lease);vertices=undefined;triangles=undefined;}
  });
 }
 releaseMesh(handle:SolidOwnedMesh):void{this.#idle();const record=this.#mesh(handle);this.#owned.delete(handle);this.#control.workspace.release(record.lease);}
 publishMesh(handle:SolidOwnedMesh):SolidMesh{this.#prepare();const record=this.#mesh(handle);this.#owned.delete(handle);this.#control.workspace.release(record.lease);return record.mesh;}
 /** 🔺️ Retain the original child while reserving and constructing its flat publication indices. */
 publishIndexedSteps(handle:SolidOwnedMesh):SolidSteps<SolidIndexedMesh>{
  this.#prepare();const record=this.#mesh(handle),control=this.#control;let lease:SolidValueReservation|undefined,indices:number[]|undefined;
  const source=function*():SolidSteps<SolidIndexedMesh>{yield;const count=3*record.mesh.triangles.length;if(!Number.isSafeInteger(count)||count>0xffff_ffff)control.refuse('indexed-limit');lease=control.workspace.reserve(count);indices=[];for(const triangle of record.mesh.triangles){yield;indices.push(triangle[0],triangle[1],triangle[2]);}return{vertices:record.mesh.vertices,indices};};
  const cleanup=()=>{indices=undefined;if(lease){control.workspace.release(lease);lease=undefined;}};
  return this.#steps(source(),mesh=>{this.#mesh(handle);this.#owned.delete(handle);record.mesh={vertices:[],triangles:[]};control.workspace.release(record.lease);cleanup();return mesh;},cleanup,()=>{this.#mesh(handle);});
 }
 booleanSteps(operation:SolidBooleanOperation,left:SolidMesh,right:SolidMesh):SolidSteps<SolidMesh>{this.#prepare();this.#operation(operation);return this.#evaluate(booleanWithControlSteps(operation,left,right,this.#control),[],false);}
 halfSpaceSteps(left:SolidMesh,plane:SolidPlane):SolidSteps<SolidMesh>{this.#prepare();return this.#evaluate(halfSpaceWithControlSteps(left,plane,this.#control),[],false);}
 booleanOwnedSteps(operation:SolidBooleanOperation,left:SolidOwnedMesh,right:SolidOwnedMesh):SolidSteps<SolidOwnedMesh>{this.#prepare();this.#operation(operation);const a=this.#mesh(left),b=this.#mesh(right);return this.#evaluate(booleanWithControlSteps(operation,a.mesh,b.mesh,this.#control),left===right?[left]:[left,right],true);}
 halfSpaceOwnedSteps(left:SolidOwnedMesh,plane:SolidPlane):SolidSteps<SolidOwnedMesh>{this.#prepare();const source=this.#mesh(left);return this.#evaluate(halfSpaceWithControlSteps(source.mesh,plane,this.#control),[left],true);}
 #operation(operation:SolidBooleanOperation):void{if(!["difference","union","intersection"].includes(operation))this.#control.refuse("unsupported-operation");}
 #evaluate(steps:SolidSteps<SolidMesh>,inputs:SolidOwnedMesh[],owned:false):SolidSteps<SolidMesh>;
 #evaluate(steps:SolidSteps<SolidMesh>,inputs:SolidOwnedMesh[],owned:true):SolidSteps<SolidOwnedMesh>;
 #evaluate(steps:SolidSteps<SolidMesh>,inputs:SolidOwnedMesh[],owned:boolean):SolidSteps<SolidMesh|SolidOwnedMesh>{
  let arena:SolidArena|undefined,pending:SolidValueReservation|undefined;const control=this.#control,check=()=>{for(const input of inputs)this.#mesh(input);},source=function*():SolidSteps<SolidMesh>{arena=new SolidArena(control.workspace,!owned);control.arena=arena;const mesh=yield* steps;if(owned)pending=yield* arena.takeSteps([mesh.vertices,mesh.triangles]);return mesh;},cleanup=()=>{if(pending){control.workspace.release(pending);pending=undefined;}if(arena){if(control.arena===arena)control.arena=undefined;arena.close();arena=undefined;}};
  return this.#steps(source(),mesh=>{if(!owned)return mesh;for(const input of inputs)this.#mesh(input);const handle=this.#handle(mesh,pending!);pending=undefined;for(const input of inputs){const record=this.#mesh(input);this.#owned.delete(input);control.workspace.release(record.lease);}return handle;},cleanup,check);
 }
 close():void{this.#idle();this.#closed=true;this.#owned.clear();this.#control.workspace.close();}
 #steps<T,R=T>(steps:SolidSteps<T>,complete:(value:T)=>R=(value=>value as unknown as R),cleanup:()=>void=()=>{},enter:()=>void=()=>{}):SolidSteps<R>{const cursor=controlledSteps(steps,this.#control),token={},wrapper=Object.create(Object.getPrototypeOf(cursor)) as SolidSteps<R>;let retired=false;const retire=()=>{retired=true;if(this.#active===token)this.#active=undefined;cleanup();};Object.defineProperties(wrapper,{
  next:{value:()=>{if(retired)return {done:true,value:undefined};this.#control.outside();this.#control.ensure();if(this.#closed)this.#control.refuse("session-closed");if(this.#builder||this.#active&&this.#active!==token)this.#control.refuse("session-active");this.#active=token;try{enter();const result=cursor.next();if(!result.done)return result;const value=complete(result.value);retire();return {done:true,value};}catch(error){retire();return this.#control.poison(error);}}},
  return:{value:(value:R)=>{if(retired)return {done:true,value};this.#control.outside();try{cursor.return(undefined as T);retire();return {done:true,value};}catch(error){retire();return this.#control.poison(error);}}},
  throw:{value:(error:unknown)=>{if(retired)throw error;this.#control.outside();this.#control.record(error);try{if(!retired)cursor.throw(error);}catch(failure){this.#control.record(failure);}finally{retire();}return this.#control.poison(error);}}
 });return Object.preventExtensions(wrapper);}
}

/** 🧊️ Capture and evaluate one regularized Boolean with bounded cooperative source turns. */
export function booleanSolidSteps(operation:SolidBooleanOperation,left:SolidMesh,right:SolidMesh,options:SolidBooleanOptions={}):SolidSteps<SolidMesh>{if(!["difference","union","intersection"].includes(operation))return fail("unsupported-operation");return new SolidBooleanEvaluation(options).booleanSteps(operation,left,right);}
/** 🧮️ Apply a regularized Boolean operation through the shared private step evaluator. */
export function booleanSolid(operation:SolidBooleanOperation,left:SolidMesh,right:SolidMesh,options:SolidBooleanOptions={}):SolidMesh{return drainSolidSteps(booleanSolidSteps(operation,left,right,options));}
function* booleanWithControlSteps(operation:SolidBooleanOperation,left:SolidMesh,right:SolidMesh,control:Control):SolidSteps<SolidMesh>{
 yield* admitSteps(left,control);yield* admitSteps(right,control);if(!left.triangles.length)return operation==="union"?yield* copyMeshSteps(right,control):{vertices:[],triangles:[]};if(!right.triangles.length)return operation!=="intersection"?yield* copyMeshSteps(left,control):{vertices:[],triangles:[]};const aBounds=(yield* boundsSteps(left))!,bBounds=(yield* boundsSteps(right))!;if(operation!=="union"&&[0,1,2].some(i=>aBounds[1][i]<=bBounds[0][i]||bBounds[1][i]<=aBounds[0][i]))return operation==="difference"?yield* copyMeshSteps(left,control):{vertices:[],triangles:[]};const low=aBounds[0].map((v,i)=>Math.min(v,bBounds[0][i])) as SolidPoint,high=aBounds[1].map((v,i)=>Math.max(v,bBounds[1][i])) as SolidPoint,origin=low.map((v,i)=>v/2+high[i]/2) as SolidPoint,extent=Math.max(...sub(high,low));if(!Number.isFinite(extent)||!(extent>0))return fail("coordinate-range");const aMesh=yield* normalizedSteps(left,origin,extent,control),bMesh=yield* normalizedSteps(right,origin,extent,control),a=new Node(control),b=new Node(control);yield* a.buildSteps(yield* polygonsSteps(aMesh,control));yield* b.buildSteps(yield* polygonsSteps(bMesh,control));if(operation==="difference"){yield* a.invertSteps();yield* a.clipToSteps(b);yield* b.clipToSteps(a);yield* b.invertSteps();yield* b.clipToSteps(a);yield* b.invertSteps();yield* a.buildSteps(yield* b.allSteps());yield* a.invertSteps();}else if(operation==="union"){yield* a.clipToSteps(b);yield* b.clipToSteps(a);yield* b.invertSteps();yield* b.clipToSteps(a);yield* b.invertSteps();yield* a.buildSteps(yield* b.allSteps());}else{yield* a.invertSteps();yield* b.clipToSteps(a);yield* b.invertSteps();yield* a.clipToSteps(b);yield* b.clipToSteps(a);yield* a.buildSteps(yield* b.allSteps());yield* a.invertSteps();}const result=yield* outputSteps(yield* a.allSteps(),control),vertices:SolidPoint[]=[];for(const p of result.vertices){yield;const point=row(control,()=>add(origin,mul(p,extent)));if(!point.every(Number.isFinite))fail("nonfinite-output-vertex");vertices.push(point);}return {vertices,triangles:result.triangles};
}
/** 🪚️ Subtract finite closed oriented triangle solids under the same Boolean admission contract. */
export function subtractSolid(left:SolidMesh,right:SolidMesh,options:SolidBooleanOptions={}):SolidMesh{return booleanSolid("difference",left,right,options);}


/** ✂️ An oriented source-space plane whose positive signed side is removed. */
export interface SolidPlane{origin:SolidPoint;normal:SolidPoint}
/** ✂️ Capture a bounded halfspace cutter and subtraction under one cumulative original control. */
export function subtractHalfSpaceSteps(left:SolidMesh,plane:SolidPlane,options:SolidBooleanOptions={}):SolidSteps<SolidMesh>{return new SolidBooleanEvaluation(options).halfSpaceSteps(left,plane);}
/** 📏️ Restrict an unbounded plane halfspace to the admitted host before shared subtraction. */
export function subtractHalfSpace(left:SolidMesh,plane:SolidPlane,options:SolidBooleanOptions={}):SolidMesh{return drainSolidSteps(subtractHalfSpaceSteps(left,plane,options));}
function* halfSpaceWithControlSteps(left:SolidMesh,plane:SolidPlane,control:Control):SolidSteps<SolidMesh>{
 yield* admitSteps(left,control);if(plane.origin.length!==3||plane.normal.length!==3||!plane.origin.every(Number.isFinite)||!plane.normal.every(Number.isFinite))return fail("invalid-halfspace-plane");const largest=Math.max(...plane.normal.map(Math.abs));if(!(largest>0))return fail("invalid-halfspace-normal");let n=plane.normal.map(v=>v/largest) as SolidPoint;n=mul(n,1/Math.hypot(...n));if(!left.triangles.length)return {vertices:[],triangles:[]};const domain=(yield* boundsSteps(left))!,origin=domain[0],extent=Math.max(...sub(domain[1],origin));const high=mul(sub(domain[1],origin),1/extent),planeOrigin=mul(sub(plane.origin,origin),1/extent),w=dot(n,planeOrigin);if(!Number.isFinite(w)||!planeOrigin.every(Number.isFinite))return fail("halfspace-coordinate-range");const[x,y,z]=high,vertices:SolidPoint[]=[row(control,()=>[0,0,0]),row(control,()=>[x,0,0]),row(control,()=>[x,y,0]),row(control,()=>[0,y,0]),row(control,()=>[0,0,z]),row(control,()=>[x,0,z]),row(control,()=>[x,y,z]),row(control,()=>[0,y,z])],distances:number[]=[];for(const point of vertices){yield;push(control,distances,dot(n,point)-w);}if(Math.max(...distances)<=0)return yield* copyMeshSteps(left,control);if(Math.min(...distances)>=0)return {vertices:[],triangles:[]};if(distances.some(d=>d!==0&&Math.abs(d)<=EPS))return fail("ambiguous-halfspace-domain-intersection");
 const faces=control.arena!.born(24,()=>[[0,3,2,1],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]]),polygons:Polygon[]=[],cap=new Weld(control);for(const face of faces){yield;const source=face.map(i=>vertices[i]),clipped:SolidPoint[]=[];for(let i=0;i<face.length;i++){yield;const j=(i+1)%face.length,a=source[i],b=source[j],da=distances[face[i]],db=distances[face[j]],inside=da>=0,nextInside=db>=0;if(inside){clipped.push(a);if(da===0)yield* cap.addSteps(a);}if(inside!==nextInside){const t=da/(da-db);if(!Number.isFinite(t)||t< -EPS||t>1+EPS)return fail("ill-conditioned-halfspace-intersection");const point=row(control,()=>add(a,mul(sub(b,a),Math.max(0,Math.min(1,t)))));clipped.push(point);yield* cap.addSteps(point);}}const clean:SolidPoint[]=[];for(const point of clipped){yield;if(!clean.length||distance(point,clean[clean.length-1])>EPS)clean.push(point);}if(clean.length>1&&distance(clean[0],clean[clean.length-1])<=EPS)clean.pop();if(clean.length>=3)polygons.push({vertices:clean,plane:polygon(source,control).plane});}
 if(cap.vertices.length<3)return fail("ambiguous-halfspace-cap");let center:SolidPoint=[0,0,0];for(const point of cap.vertices){yield;center=add(center,mul(point,1/cap.vertices.length));}const outward=mul(n,-1),axis=Math.abs(outward[0])<=Math.abs(outward[1])&&Math.abs(outward[0])<=Math.abs(outward[2])?[1,0,0] as SolidPoint:Math.abs(outward[1])<=Math.abs(outward[2])?[0,1,0] as SolidPoint:[0,0,1] as SolidPoint;let u=cross(outward,axis);u=mul(u,1/Math.hypot(...u));const v=cross(outward,u),ordered:{point:SolidPoint;angle:number}[]=[];for(const point of cap.vertices){yield;const d=sub(point,center);ordered.push(control.arena!.born(1,()=>({point,angle:Math.atan2(dot(d,v),dot(d,u))})));}yield* sortSolidSteps(ordered,(a,b)=>a.angle-b.angle);const ring:SolidPoint[]=[];for(const row of ordered){yield;ring.push(row.point);}polygons.push({vertices:ring,plane:{normal:outward,w:dot(outward,ring[0])}});const cutter=yield* outputSteps(polygons,control);for(let i=0;i<cutter.vertices.length;i++){yield;cutter.vertices[i]=row(control,()=>add(origin,mul(cutter.vertices[i],extent)));if(!cutter.vertices[i].every(Number.isFinite))return fail("nonfinite-output-vertex");}return yield* booleanWithControlSteps("difference",left,cutter,control);
}
/** 🕰️ Owned host cooperation controls captured once before a Boolean evaluation starts. */
export interface SolidBooleanAsyncOptions extends SolidBooleanOptions{yieldEvery?:number;cooperate?:()=>Promise<void>;}
async function drainSolidAsync<T>(steps:SolidSteps<T>,yieldEvery:number,cooperate:()=>Promise<void>):Promise<T>{try{let turns=0;for(;;){const step=steps.next();if(step.done)return step.value;if(++turns===yieldEvery){turns=0;await cooperate();}}}finally{steps.return(undefined as T);}}
function asyncPolicy(options:SolidBooleanAsyncOptions):{yieldEvery:number;cooperate:()=>Promise<void>}{const {yieldEvery:cadence,cooperate:host}=options,yieldEvery=cadence===undefined?256:cadence,cooperate=host===undefined?()=>new Promise<void>(accept=>setTimeout(accept,0)):host;if(!Number.isSafeInteger(yieldEvery)||yieldEvery<1||typeof cooperate!=="function")fail("invalid-yield-policy");return {yieldEvery,cooperate};}
/** 🌐️ Yield a captured regularized Boolean evaluation to the host without partial publication. */
export async function booleanSolidAsync(operation:SolidBooleanOperation,left:SolidMesh,right:SolidMesh,options:SolidBooleanAsyncOptions={}):Promise<SolidMesh>{const policy=asyncPolicy(options),steps=booleanSolidSteps(operation,left,right,options);return drainSolidAsync(steps,policy.yieldEvery,policy.cooperate);}
/** 🌗️ Yield halfspace construction and subtraction under one cumulative captured evaluation. */
export async function subtractHalfSpaceAsync(left:SolidMesh,plane:SolidPlane,options:SolidBooleanAsyncOptions={}):Promise<SolidMesh>{const policy=asyncPolicy(options),steps=subtractHalfSpaceSteps(left,plane,options);return drainSolidAsync(steps,policy.yieldEvery,policy.cooperate);}

/** 📐 Proves strict plane separation for represented finite binary64 vertices. */
function exactSharedVertexSeparation(triangle:readonly (readonly number[])[],other:readonly (readonly number[])[]):boolean {
 if(triangle.length!==3||other.length!==2||[...triangle,...other].some(p=>p.length!==3||p.some(x=>!Number.isFinite(x))))return false;
 const view=new DataView(new ArrayBuffer(8));
 const parts=[...triangle,...other].flat().map(x=>{view.setFloat64(0,x);const bits=view.getBigUint64(0),exp=Number((bits>>52n)&2047n),mantissa=bits&((1n<<52n)-1n),n=(bits>>63n?-1n:1n)*(exp?mantissa+(1n<<52n):mantissa);return {n,e:(exp||1)-1075};});
 const min=Math.min(...parts.filter(x=>x.n!==0n).map(x=>x.e),0),v=parts.map(x=>x.n<<BigInt(x.e-min)),p=Array.from({length:5},(_,i)=>v.slice(i*3,i*3+3));
 const sub=(a:bigint[],b:bigint[])=>a.map((x,i)=>x-b[i]!);const u=sub(p[1]!,p[0]!),w=sub(p[2]!,p[0]!),n=[u[1]!*w[2]!-u[2]!*w[1]!,u[2]!*w[0]!-u[0]!*w[2]!,u[0]!*w[1]!-u[1]!*w[0]!];
 const side=(q:bigint[])=>sub(q,p[0]!).reduce((sum,x,i)=>sum+x*n[i]!,0n),a=side(p[3]!),b=side(p[4]!);return a>0n&&b>0n||a<0n&&b<0n;
}
