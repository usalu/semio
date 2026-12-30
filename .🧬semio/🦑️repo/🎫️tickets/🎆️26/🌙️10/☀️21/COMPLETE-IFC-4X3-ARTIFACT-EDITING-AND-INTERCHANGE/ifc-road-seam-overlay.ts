import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const file=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/triangulated.ts');
export const preimage='0b9658fb97b79242ec1a314047d2219fe29bce3fa73439bd0995aa1517d32784';
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error('road seam anchor '+a);return s.replace(a,()=>b)};
export function source(s:string):string{
 s=replace(s,"const cross=(a:SolidPoint,b:SolidPoint,c:SolidPoint)=>{if(![...a,...b,...c].every(Number.isSafeInteger))return;",`const axis=(a:SolidPoint,b:SolidPoint)=>{const different=[0,1,2].filter(i=>a[i]!==b[i]);return different.length===1?different[0]:undefined;};
  const cross=(a:SolidPoint,b:SolidPoint,c:SolidPoint)=>{const k=axis(a,b);if(k!==undefined&&[0,1,2].every(i=>i===k||a[i]===c[i]))return [0n,0n,0n];if(![...a,...b,...c].every(Number.isSafeInteger))return;`);
 s=replace(s,'parts:{candidate:Candidate;distance:bigint}[]=[];', 'parts:{candidate:Candidate;distance:bigint|number}[]=[];');
 s=replace(s,`const d=b.map((n,i)=>BigInt(n)-BigInt(a[i]!)),q=p.map((n,i)=>BigInt(n)-BigInt(a[i]!)),length=d.reduce((s,n)=>s+n*n,0n),along=q.reduce((s,n,i)=>s+n*d[i]!,0n);if(!(along>0n&&along<length))continue;`,`let along:bigint|number;const k=axis(a,b);
     if(k!==undefined){if(!(Math.min(a[k]!,b[k]!)<p[k]!&&p[k]!<Math.max(a[k]!,b[k]!)))continue;along=a[k]!<b[k]!?p[k]!: -p[k]!;}
     else{const d=b.map((n,i)=>BigInt(n)-BigInt(a[i]!)),q=p.map((n,i)=>BigInt(n)-BigInt(a[i]!)),length=d.reduce((s,n)=>s+n*n,0n),distance=q.reduce((s,n,i)=>s+n*d[i]!,0n);if(!(distance>0n&&distance<length))continue;along=distance;}`);
 return s;
}
export function update():string{const text=readFileSync(file,'utf8');if(createHash('sha256').update(text).digest('hex')!==preimage)throw Error('road seam preimage');return source(text)}
export function register():void{const text=update();plugin({name:'road-exact-seam',setup(builder){builder.onLoad({filter:/triangulated\.ts$/},args=>resolve(args.path)===file?{contents:text,loader:'ts',resolveDir:dirname(file)}:undefined)}})}
