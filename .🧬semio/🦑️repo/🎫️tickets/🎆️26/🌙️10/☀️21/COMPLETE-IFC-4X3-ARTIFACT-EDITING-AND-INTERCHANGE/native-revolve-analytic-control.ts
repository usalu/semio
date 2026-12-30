import { writeFile } from "node:fs/promises";
import { resolve } from "node:path";
const ring=[[1.5,-1],[2.5,-1],[2.5,1],[1.5,1]],segments=24,positions:number[][]=[],indices:number[]=[];
for(let k=0;k<=segments;k++)for(const [r,y] of ring){const a=Math.PI*k/(2*segments);positions.push([10-y,20+r*Math.cos(a)-2,3-r*Math.sin(a)]);}
const caps=[[0,1,2],[0,2,3]];
for(const [a,b,c] of caps)indices.push(a,b,c,segments*4+a,segments*4+c,segments*4+b);
for(let k=0;k<segments;k++)for(let j=0;j<4;j++){const a=k*4+j,b=k*4+(j+1)%4,A=a+4,B=b+4;indices.push(a,B,b,a,A,B);}
await writeFile(resolve(import.meta.dirname,"🗑️generated/native-revolve-analytic-control.json"),JSON.stringify({positions,indices}));
