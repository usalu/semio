import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import sharp from "sharp";
import {SparseWand,type Grant} from "./wand-sparse-prototype";
const g:Grant={work:254,capacity:2048,copy:2048,release:2048};
function execute(pixels:Uint8Array,w:number,h:number,seed:number,tolerance:number,expected:Uint8Array){
  const job=new SparseWand(pixels,w,h,seed,tolerance);
  for(const denial of [{...g,work:0},{...g,copy:4},{...g,capacity:327}]){assert.deepEqual(job.advance(denial),{work:0,capacity:0,copy:0,release:0});assert.equal(job.tail,0);}
  let turns=0;while(job.phase!=="done"){const r=job.advance(g);assert(r.work<=g.work&&r.capacity<=g.capacity&&r.copy<=g.copy);assert(++turns<100000);}
  assert.deepEqual(job.coverage(),expected);const stats={turns,...job.totals,pages:job.pages.size,chunks:job.queue.size};
  job.cancel();assert.deepEqual(job.close({...g,release:0}),{work:0,capacity:0,copy:0,release:0});
  while(job.phase!=="closed"){let r=job.close({...g,work:1,copy:8,release:256});assert(r.release<=256);}
  assert.equal(job.totals.release,stats.capacity);return stats;
}
const rows=JSON.parse(await readFile("\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f532}\uFE0Fpixels/\u270D\uFE0Fediting/\u{1f9ea}\uFE0Ftests/\u{1f9eb}\uFE0Ffixtures/\u{1f523}\uFE0F.json","utf8")).floodSelections;
for(const row of rows.filter((x:any)=>!x.selection)){const {width,height,pixels}=row.image;execute(Uint8Array.from(pixels),width,height,row.seed[1]*width+row.seed[0],row.tolerance,Uint8Array.from(row.expected));}
for(const size of [512,1024,2048]){
  const bytes=new Uint8Array(size*size*4);for(let i=3;i<bytes.length;i+=4)bytes[i]=255;
  const expected=new Uint8Array(size*size);for(let y=120;y<137;y++)for(let x=90;x<113;x++){bytes[(y*size+x)*4]=255;expected[y*size+x]=255;}
  const stats=execute(bytes,size,size,120*size+90,0,expected);console.log("sparse",size,JSON.stringify(stats));
  if(size===512){const out=await sharp(Buffer.from(expected),{raw:{width:size,height:size,channels:1}}).png().raw().toBuffer();assert.equal(out.length,size*size*3);}
}
const size=512,bytes=new Uint8Array(size*size*4),expected=new Uint8Array(size*size).fill(255);
console.log("solid",size,JSON.stringify(execute(bytes,size,size,0,0,expected)));
for(let stop=0;stop<40;stop++) {const p=new SparseWand(bytes,size,size,0,0);for(let i=0;i<stop;i++)p.advance({...g,work:7});p.cancel();while(p.phase!=="closed")p.close({...g,work:1,copy:8,release:256});assert.equal(p.totals.release,p.totals.capacity);}
console.log("Sparse model oracle, denied grants, partial cancellation and modeled retirement passed");
