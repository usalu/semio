/** 📏 Refutes identity UV interpretation for the four original lower polylines. */
import {createHash} from "node:crypto";
import {parseIfc4x3Step,ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {admitIfcCubicLinearSurface} from "./ifc-cubic-linear-surface.ts";
import cases from "./ifc-cube-lower-chart-case.json";
const scale=10n**16n;
const decimal=(s:string)=>{const m=/^([+-]?)([0-9]{1,32})(?:\.([0-9]{0,16}))?$/.exec(s.trim());if(!m)throw Error("chart.decimal");const x=BigInt(m[2]!)*scale+BigInt((m[3]??"").padEnd(16,"0"));return m[1]==="-"?-x:x};
const ref=(v:any):bigint=>{if(v?.kind!=="reference")throw Error("chart.ref");return v.value};
const list=(v:any):any[]=>{if(v?.kind!=="aggregate")throw Error("chart.list");return v.value};
/** 🧭 Checks source-owned incidence and proves strict v-domain separation. */
export async function auditLowerChart(source:string,signal?:AbortSignal){
 signal?.throwIfAborted();if(new TextEncoder().encode(source).length>250000||createHash("sha256").update(source).digest("hex")!==cases.source)throw Error("chart.source");
 const snapshot=await parseIfc4x3Step(source,{signal,batchSize:128,maxEntities:4096}),graph=new Map(snapshot.entities.map(e=>[e.id,e])),lines=source.split(/\r?\n/),get=(n:number,name:string)=>{const e=graph.get(BigInt(n));if(!e||e.name!==name||e.complex?.length)throw Error("chart.entity");return e};
 const line=(n:number)=>{const rows=lines.filter(x=>new RegExp("^#"+n+"=").test(x));if(rows.length!==1)throw Error("chart.lexical");return rows[0]!};
 const point=(n:number)=>{const e=get(n,"IFCCARTESIANPOINT"),v=list(e.args[0]);if(v.length!==2||!v.every(x=>Number.isFinite(ifcNumber(x))))throw Error("chart.dimension");const m=/IFCCARTESIANPOINT\(\(([^,]+),([^,]+)\)\);$/.exec(line(n));if(!m)throw Error("chart.point");return [decimal(m[1]!),decimal(m[2]!)]};
 const out=[];
 for(const row of cases.rows){signal?.throwIfAborted();const face=get(row.face,"IFCADVANCEDFACE"),surface=get(row.surface,"IFCBSPLINESURFACEWITHKNOTS"),edge=get(row.edge,"IFCEDGECURVE"),curve=get(row.curve,"IFCPOLYLINE");
  if(ref(face.args[1])!==surface.id||ref(edge.args[2])!==curve.id)throw Error("chart.owner");
  const bound=get(Number(ref(list(face.args[0])[0])),"IFCFACEOUTERBOUND"),loop=get(Number(ref(bound.args[0])),"IFCEDGELOOP");if(!list(loop.args[0]).some(x=>{const e=get(Number(ref(x)),"IFCORIENTEDEDGE");return ref(e.args[2])===edge.id}))throw Error("chart.incidence");
  const patch=admitIfcCubicLinearSurface(id=>graph.get(id),surface.id);if(patch.domain.v[0]!==row.uv[0]||patch.domain.v[1]!==row.uv[1])throw Error("chart.domain");
  const m=/,\(([-+0-9.]+),([-+0-9.]+)\),\.UNSPECIFIED\.\);$/.exec(line(row.surface));if(!m)throw Error("chart.knots");const low=decimal(m[1]!),high=decimal(m[2]!);if(low!==BigInt(row.uv[0]!)*scale||high!==BigInt(row.uv[1]!)*scale)throw Error("chart.knots");
  const endpoints=list(curve.args[0]);if(endpoints.length!==2)throw Error("chart.curve");const ys=endpoints.map(x=>point(Number(ref(x)))[1]!).sort((a,b)=>a<b?-1:a>b?1:0),expected=row.y.map(decimal).sort((a,b)=>a<b?-1:a>b?1:0);if(ys.some((v,i)=>v!==expected[i]))throw Error("chart.value");const gap=low-ys[1]!;if(gap<=0n)throw Error("chart.overlap");
  out.push(Object.freeze({edge:row.edge,face:row.face,surface:row.surface,curve:row.curve,gapNumerator:String(gap),denominator:String(scale),status:"identity-uv-refused" as const}));await new Promise<void>(resolve=>setTimeout(resolve,0));
 }
 signal?.throwIfAborted();return Object.freeze(out);
}
