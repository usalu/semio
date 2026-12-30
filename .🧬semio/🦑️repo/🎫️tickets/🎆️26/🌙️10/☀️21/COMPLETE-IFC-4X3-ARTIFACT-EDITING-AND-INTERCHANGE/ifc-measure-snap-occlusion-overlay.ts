import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const sourceFile=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts');
export const preimage='02d77d083371fc0c8ae452f4ceadd980121a00b63e1d714fd8a534feea51aacf';
function replace(input:string,a:string,b:string){if(input.split(a).length!==2)throw Error('Snap occlusion anchor: '+a.slice(0,100));return input.replace(a,b);}
export function snapOcclusionSource(input:string){
 input=replace(input,'if(!Number.isFinite(size)||size===0)return Infinity;','if(!Number.isFinite(size))return 0;if(size===0)return Math.hypot(x-a[0],y-a[1]);');
 input=replace(input,'const t=Math.max(0,Math.min(1,((x-a[0])*dx+(y-a[1])*dy)/size));return Math.hypot(x-a[0]-t*dx,y-a[1]-t*dy);','const along=((x-a[0])*dx+(y-a[1])*dy)/size;if(!Number.isFinite(along))return 0;const t=Math.max(0,Math.min(1,along)),distance=Math.hypot(x-a[0]-t*dx,y-a[1]-t*dy);return Number.isFinite(distance)?distance:0;');
 input=replace(input,"const [a,b,c]=other.points,area=edge(a,b,c[0],c[1]);if(!Number.isFinite(area)||Math.abs(area)<1e-6)continue;",`const [a,b,c]=other.points;if(!a.every(Number.isFinite)||!b.every(Number.isFinite)||!c.every(Number.isFinite))return;
   if(sx<Math.min(a[0],b[0],c[0])-1||sx>Math.max(a[0],b[0],c[0])+1||sy<Math.min(a[1],b[1],c[1])-1||sy>Math.max(a[1],b[1],c[1])+1)continue;
   const area=edge(a,b,c[0],c[1]);if(!Number.isFinite(area)||Math.abs(area)<1e-6)break;`);
 input=replace(input,'const sign=Math.sign(area),inside=sign*edge(a,b,sx,sy)>=0&&sign*edge(b,c,sx,sy)>=0&&sign*edge(c,a,sx,sy)>=0;','const ab=edge(a,b,sx,sy),bc=edge(b,c,sx,sy),ca=edge(c,a,sx,sy);if(!Number.isFinite(ab)||!Number.isFinite(bc)||!Number.isFinite(ca))break;const sign=Math.sign(area),inside=sign*ab>=0&&sign*bc>=0&&sign*ca>=0;');
 return input;
}
export function register(){const source=readFileSync(sourceFile,'utf8');if(createHash('sha256').update(source).digest('hex')!==preimage)throw Error('Snap occlusion preimage changed');const contents=snapOcclusionSource(source);plugin({name:'snap-occlusion',setup(build){const filter=new RegExp('^'+sourceFile.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(sourceFile)}));}});}
