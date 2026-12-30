/** 📐 Proves strict plane separation for represented finite binary64 vertices. */
export function exactSharedVertexSeparation(triangle:readonly (readonly number[])[],other:readonly (readonly number[])[]):boolean {
 if(triangle.length!==3||other.length!==2||[...triangle,...other].some(p=>p.length!==3||p.some(x=>!Number.isFinite(x))))return false;
 const view=new DataView(new ArrayBuffer(8));
 const parts=[...triangle,...other].flat().map(x=>{view.setFloat64(0,x);const bits=view.getBigUint64(0),exp=Number((bits>>52n)&2047n),mantissa=bits&((1n<<52n)-1n),n=(bits>>63n?-1n:1n)*(exp?mantissa+(1n<<52n):mantissa);return {n,e:(exp||1)-1075};});
 const min=Math.min(...parts.filter(x=>x.n!==0n).map(x=>x.e),0),v=parts.map(x=>x.n<<BigInt(x.e-min)),p=Array.from({length:5},(_,i)=>v.slice(i*3,i*3+3));
 const sub=(a:bigint[],b:bigint[])=>a.map((x,i)=>x-b[i]!);const u=sub(p[1]!,p[0]!),w=sub(p[2]!,p[0]!),n=[u[1]!*w[2]!-u[2]!*w[1]!,u[2]!*w[0]!-u[0]!*w[2]!,u[0]!*w[1]!-u[1]!*w[0]!];
 const side=(q:bigint[])=>sub(q,p[0]!).reduce((sum,x,i)=>sum+x*n[i]!,0n),a=side(p[3]!),b=side(p[4]!);return a>0n&&b>0n||a<0n&&b<0n;
}
