import {join} from "node:path";
const out=join(import.meta.dir,"🗑️generated","jpeg-paged");
for(const side of [960,1600]){
 let seed=3862353319;const pixels=Buffer.alloc(side*side*4);
 for(let i=0;i<pixels.length;i++){seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;pixels[i]=seed>>>24}
 await Bun.write(join(out,"rgba-"+side+".bin"),pixels);console.log("raw",side,pixels.length);
}
