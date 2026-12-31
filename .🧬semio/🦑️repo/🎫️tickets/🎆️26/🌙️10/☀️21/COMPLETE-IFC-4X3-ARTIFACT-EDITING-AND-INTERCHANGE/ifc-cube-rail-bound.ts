/** 📏 Certifies a rational bound for one exact-source rail without admitting a face. */
import cases from './ifc-cube-rail-bound-cases.json';
const scale=10n**16n;
const decimal=(s:string)=>{const m=/^(-?)(\d+)\.(\d{1,16})$/.exec(s);if(!m)throw Error('rail.decimal');const n=BigInt(m[2]!)*scale+BigInt(m[3]!.padEnd(16,'0'));return m[1]?-n:n};
const abs=(n:bigint)=>n<0n?-n:n;
/** 🔒 Certifies only the pinned source and refuses to publish a trimmed face. */
export async function inspectCubeRailBound(source:string,options:{signal?:AbortSignal;maxBytes?:number}={}){
 options.signal?.throwIfAborted();const limit=options.maxBytes??250000;if(!Number.isSafeInteger(limit)||limit<1||limit>250000||typeof source!=='string'||source.length>limit)throw RangeError('rail.source-limit');const bytes=new TextEncoder().encode(source);if(bytes.length>limit)throw RangeError('rail.source-limit');
 const hash=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),v=>v.toString(16).padStart(2,'0')).join('');options.signal?.throwIfAborted();if(hash!==cases.sourceSha256)throw Error('rail.source-digest');
 for(const row of ['#131= IFCADVANCEDFACE((#121),#122,.F.);','#93= IFCEDGECURVE(#36,#38,#92,.T.);','#92= IFCPOLYLINE((#91,#90));','#36= IFCVERTEXPOINT(#37);','#38= IFCVERTEXPOINT(#39);','#122= IFCBSPLINESURFACEWITHKNOTS(3,1,((#123,#124),(#125,#126),(#127,#128),(#129,#130)),.UNSPECIFIED.,.F.,.F.,.U.,(4,4),(2,2),(0.0,1224.74487139159),(3.0,4.0),.UNSPECIFIED.);'])if(!source.includes(row))throw Error('rail.topology');
 const point=(id:number)=>{const m=new RegExp('(?:^|\\n)#'+id+'= IFCCARTESIANPOINT\\(\\(([^()]+)\\)\\);').exec(source);if(!m)throw Error('rail.point');const p=m[1]!.split(',');if(p.length!==3)throw Error('rail.dimension');return p.map(decimal)};
 const p=cases.controls.map(point),curve=cases.curvePoints.map(point),vertex=cases.vertexPoints.map(point);for(let j=0;j<2;j++)for(let k=0;k<3;k++)if(p[j?3:0]![k]!==curve[j]![k]||curve[j]![k]!==vertex[j]![k])throw Error('rail.endpoint');
 const first=p[0]!,last=p[3]!,a=p[1]!.map((n,k)=>3n*n-2n*first[k]!-last[k]!),b=p[2]!.map((n,k)=>3n*n-first[k]!-2n*last[k]!);return {status:'wire-only' as const,e:a.map(String),f:b.map(String),coordinateBoundNumerators:a.map((x,k)=>String(abs(x)>abs(b[k]!)?abs(x):abs(b[k]!))),coordinateBoundDenominator:String(4n*scale)};
}
