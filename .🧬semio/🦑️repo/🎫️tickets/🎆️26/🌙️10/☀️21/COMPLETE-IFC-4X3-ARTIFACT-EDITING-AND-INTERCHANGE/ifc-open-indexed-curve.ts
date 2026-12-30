export type Point3=[number,number,number];
export type CurveSegment={kind:'line'|'arc';indices:readonly number[]};
/** 🎟️ Share a non-replenishable work and output grant across every mapped curve. */
export class CurveBudget {
 #work:number;#segments:number;
 constructor(work:number,segments:number){if(!Number.isSafeInteger(work)||work<1||work>4000000||!Number.isSafeInteger(segments)||segments<1||segments>65536)throw Error('ifc.centerline.limit');this.#work=work;this.#segments=segments;}
 takeWork(count=1){if(!Number.isSafeInteger(count)||count<1||this.#work<count)throw Error('ifc.centerline.limit');this.#work-=count;}
 takeSegment(){if(this.#segments<1)throw Error('ifc.centerline.limit');this.#segments--;}
}
export type CurveControl={signal:AbortSignal;maxWork:number;maxSegments:number;budget:CurveBudget;batch:number;yieldControl:()=>Promise<void>;checkCurrent:()=>void;fullCircleSegments:(radiusMetres:number,toleranceMetres:number,maxSegments:number)=>number;progress?:(work:number,limit:number)=>void};
export type CurveLine=[Point3,Point3];
const sub=(a:Point3,b:Point3):Point3=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const dot=(a:Point3,b:Point3)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const cross=(a:Point3,b:Point3):Point3=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const mul=(a:Point3,s:number):Point3=>[a[0]*s,a[1]*s,a[2]*s];
const add=(a:Point3,b:Point3):Point3=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]];
const fail=():never=>{throw Error('ifc.centerline.unsupported')};

/** 🧵 Sample a connected open 3D indexed line/arc path under one finite world-space error and work grant. */
export async function sampleOpenIndexedCurve(points:readonly Point3[],segments:readonly CurveSegment[],matrix:readonly number[],metresPerUnit:number,toleranceMetres:number,control:CurveControl):Promise<CurveLine[]>{
 const {signal,maxWork,maxSegments,budget,batch,yieldControl,checkCurrent,fullCircleSegments,progress}=control;
 if(!Number.isSafeInteger(maxWork)||maxWork<1||maxWork>4000000||!Number.isSafeInteger(maxSegments)||maxSegments<4||maxSegments>65536||!(budget instanceof CurveBudget)||!Number.isSafeInteger(batch)||batch<1||batch>1024||points.length<2||points.length>maxWork||segments.length<1||segments.length>maxWork||matrix.length!==16||matrix.some(n=>!Number.isFinite(n))||matrix[3]!==0||matrix[7]!==0||matrix[11]!==0||matrix[15]!==1||!(metresPerUnit>0)||!Number.isFinite(metresPerUnit)||!(toleranceMetres>0)||!Number.isFinite(toleranceMetres)||typeof fullCircleSegments!=='function'||typeof checkCurrent!=='function')return fail();
 let work=0;const guard=()=>{signal.throwIfAborted();checkCurrent();};const tick=async()=>{if(++work>maxWork)fail();budget.takeWork();if(work%batch===0){guard();progress?.(work,maxWork);await yieldControl();guard();}};guard();
 const a=matrix.slice(),linear=[a[0]!,a[1]!,a[2]!,a[4]!,a[5]!,a[6]!,a[8]!,a[9]!,a[10]!],extent=Math.max(...linear.map(Math.abs));
 if(!(extent>0)||!Number.isFinite(extent))return fail();const [m0,m1,m2,m3,m4,m5,m6,m7,m8]=linear.map(n=>n/extent) as [number,number,number,number,number,number,number,number,number];
 const determinant=m0*(m4*m8-m5*m7)-m3*(m1*m8-m2*m7)+m6*(m1*m5-m2*m4);if(!Number.isFinite(determinant)||Math.abs(determinant)<128*Number.EPSILON)return fail();
 const norm=Math.hypot(...linear)*metresPerUnit;if(!(norm>0)||!Number.isFinite(norm))return fail();
 const world=(p:Point3):Point3=>{const out:Point3=[(a[0]!*p[0]+a[4]!*p[1]+a[8]!*p[2]+a[12]!)*metresPerUnit,(a[1]!*p[0]+a[5]!*p[1]+a[9]!*p[2]+a[13]!)*metresPerUnit,(a[2]!*p[0]+a[6]!*p[1]+a[10]!*p[2]+a[14]!)*metresPerUnit];if(out.some(n=>!Number.isFinite(n)))return fail();return out};
 let magnitude=Math.max(1,...[a[12]!,a[13]!,a[14]!].map(n=>Math.abs(n*metresPerUnit)));const ownedPoints:Point3[]=[];
 for(const p of points){await tick();if(!Array.isArray(p)||p.length!==3||p.some(n=>!Number.isFinite(n)))return fail();const captured:Point3=[p[0],p[1],p[2]];ownedPoints.push(captured);magnitude=Math.max(magnitude,...world(captured).map(Math.abs));}
 if(magnitude*128*Number.EPSILON>toleranceMetres/4)return fail();
 const result:CurveLine[]=[];let last:number|undefined;
 const index=(n:number)=>{if(!Number.isSafeInteger(n)||n<1||n>ownedPoints.length)return fail();return n-1};
 const append=async(left:Point3,right:Point3)=>{await tick();if(result.length>=maxSegments||left.every((n,i)=>n===right[i]))return fail();budget.takeSegment();result.push([left,right]);};
 for(const segment of segments){
  await tick();if(!segment||!Array.isArray(segment.indices)||segment.indices.length>maxWork||(segment.kind==='arc'?segment.indices.length!==3:segment.kind!=='line'||segment.indices.length<2))return fail();
  const kind=segment.kind,entries=segment.indices.slice(),ids:number[]=[];for(const value of entries){await tick();ids.push(index(value));}
  if(last!==undefined&&last!==ids[0])return fail();
  if(kind==='line'){
   for(let i=1;i<ids.length;i++){if(ids[i-1]===ids[i])return fail();await append(world(ownedPoints[ids[i-1]!]!),world(ownedPoints[ids[i]!]!));}
  }else{
   const p=ownedPoints[ids[0]!]!,middle=ownedPoints[ids[1]!]!,end=ownedPoints[ids[2]!]!,u=sub(middle,p),v=sub(end,p),size=Math.max(...u.map(Math.abs),...v.map(Math.abs));
   if(!(size>0)||!Number.isFinite(size))return fail();const un=mul(u,1/size),vn=mul(v,1/size),normal=cross(un,vn),n2=dot(normal,normal);
   if(!Number.isFinite(n2)||n2<=1e-16)return fail();
   const offset=mul(add(mul(cross(vn,normal),dot(un,un)),mul(cross(normal,un),dot(vn,vn))),size/(2*n2)),radius=Math.hypot(...offset),center=add(p,offset);
   if(!(radius>0)||!Number.isFinite(radius)||center.some(n=>!Number.isFinite(n)))return fail();
   const x=mul(offset,-1/radius),z=mul(normal,1/Math.sqrt(n2)),y=cross(z,x),angle=(q:Point3)=>{const r=sub(q,center),t=Math.atan2(dot(r,y),dot(r,x));return (t+2*Math.PI)%(2*Math.PI)},mid=angle(middle),finish=angle(end),epsilon=128*Number.EPSILON;
   if(!(mid>epsilon&&finish>mid+epsilon&&finish<2*Math.PI-epsilon))return fail();
   const bound=radius*norm;if(!(bound>0)||!Number.isFinite(bound))return fail();
   const residual=Math.max(Math.abs(Math.hypot(...sub(middle,center))-radius),Math.abs(Math.hypot(...sub(end,center))-radius),Math.abs(dot(sub(middle,p),z)),Math.abs(dot(sub(end,p),z)))*norm;
   const centerMagnitude=Math.max(magnitude,bound,...world(center).map(Math.abs));if(!Number.isFinite(residual)||residual>toleranceMetres/8||centerMagnitude*1024*Number.EPSILON/Math.sqrt(n2)>toleranceMetres/4)return fail();
   const full=fullCircleSegments(bound,toleranceMetres/2,maxSegments);guard();if(!Number.isSafeInteger(full)||full<4||full>maxSegments)return fail();let from=world(p);
   for(const [start,stop,exact] of [[0,mid,middle],[mid,finish,end]] as [number,number,Point3][]){
    const span=stop-start,count=Math.max(1,Math.ceil(full*span/(2*Math.PI)));if(!Number.isSafeInteger(count)||count>maxSegments-result.length||(span/count)**2*.125*(1+64*Number.EPSILON)>toleranceMetres/(2*bound))return fail();
    for(let i=1;i<=count;i++){const t=start+(stop-start)*i/count,local=i===count?exact:add(center,add(mul(x,radius*Math.cos(t)),mul(y,radius*Math.sin(t)))),to=world(local);await append(from,to);from=to;}
   }
  }
  last=ids.at(-1);
 }
 guard();return result;
}
