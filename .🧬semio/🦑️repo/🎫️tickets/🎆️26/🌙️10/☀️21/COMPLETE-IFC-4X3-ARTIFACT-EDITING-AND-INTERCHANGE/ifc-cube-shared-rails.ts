/** 🧭 Checks the pinned cube's shared cubic rails and lower plane hypothesis. */
import cases from './ifc-cube-shared-rails.json';
const scale=10n**16n;
const decimal=(s:string)=>{const m=/^(-?)(\d+)\.(\d{1,16})$/.exec(s);if(!m)throw Error('rails.decimal');const n=BigInt(m[2]!)*scale+BigInt(m[3]!.padEnd(16,'0'));return m[1]?-n:n};
const abs=(n:bigint)=>n<0n?-n:n;
/** 🔒 Certifies exact-source boundary facts without admitting a surface. */
export async function inspectCubeSharedRails(source:string, signal?:AbortSignal){
 signal?.throwIfAborted();if(new TextEncoder().encode(source).length>250000)throw RangeError('rails.source-limit');
 const hash=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',new TextEncoder().encode(source))),v=>v.toString(16).padStart(2,'0')).join('');signal?.throwIfAborted();if(hash!==cases.sourceSha256)throw Error('rails.source-digest');
 const row=(id:number)=>{const m=new RegExp('(?:^|\\n)#'+id+'= ([^;]+);').exec(source);if(!m)throw Error('rails.entity');return m[1]!};
 const point=(id:number)=>{const m=/^IFCCARTESIANPOINT\(\(([^()]+)\)\)$/.exec(row(id));if(!m)throw Error('rails.point');return m[1]!.split(',').map(decimal)};
 if(row(101)!=='IFCAXIS2PLACEMENT3D(#102,#103,#8)'||row(102)!=='IFCCARTESIANPOINT((-0.5,-0.5,0.0))'||row(103)!=='IFCDIRECTION((0.0,0.0,-1.0))'||row(8)!=='IFCDIRECTION((1.0,0.0,0.0))')throw Error('rails.plane');
 const rails=cases.rails.map(c=>{signal?.throwIfAborted();const a=c.left.map(point),b=c.right.map(point);if(a.some((p,i)=>p.length!==3||p.some((v,j)=>v!==b[i]![j])))throw Error('rails.controls');const curve=row(c.curve);if(!curve.startsWith('IFCPOLYLINE(('))throw Error('rails.curve');const ids=Array.from(curve.matchAll(/#(\d+)/g),x=>Number(x[1]));if(ids.length!==2)throw Error('rails.curve');const v=c.vertices.map(point),q=ids.map(point);if([0,1].some(i=>a[i?3:0]!.some((n,k)=>n!==v[i]![k]||n!==q[i]![k])))throw Error('rails.endpoints');const e=a[1]!.map((n,k)=>3n*n-2n*a[0]![k]!-a[3]![k]!),f=a[2]!.map((n,k)=>3n*n-a[0]![k]!-2n*a[3]![k]!);return {edge:c.edge,e:e.map(String),f:f.map(String),bound:e.map((n,k)=>String(abs(n)>abs(f[k]!)?abs(n):abs(f[k]!)))}});
 const lower=cases.lower.map(c=>{const mismatches=c.points.map((id,i)=>{const q=point(id),v=point(c.vertices[i]!);if(q.length!==2||v.length!==3)throw Error('rails.dimension');const world=[q[0]!,q[1]!,0n],plane=[-scale/2n+q[0]!,-scale/2n-q[1]!,0n];return {worldMatches:world.every((n,k)=>n===v[k]),planeMatches:plane.every((n,k)=>n===v[k])}});return {edge:c.edge,mismatches}});
 return {status:'wire-only',rails,lower};
}
