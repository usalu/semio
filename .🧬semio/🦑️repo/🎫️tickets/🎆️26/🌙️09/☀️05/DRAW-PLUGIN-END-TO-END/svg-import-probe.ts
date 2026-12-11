/** 🧪️ Measures the TypeScript SVG importer on the Draw mixed-shape workload. */
import { createRequire } from "node:module";
import { SvgImportJob } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🟦️.ts";

const { JSDOM }=createRequire(`${process.cwd()}/package.json`)("jsdom");
const DOMParser=new JSDOM().window.DOMParser;
Reflect.set(globalThis,"DOMParser",DOMParser);
for (const [columns,rows] of [[8,6],[16,12],[32,24]]) {
  const count=columns*rows,width=columns*24,height=rows*24;
  const shapes=Array.from({length:count},(_,index)=>{
    const x=index%columns*24,y=Math.floor(index/columns)*24;
    if(index%3===0)return `<rect x="${x+3}" y="${y+3}" width="18" height="18" rx="3" fill="#0c4aa4"/>`;
    if(index%3===1)return `<ellipse cx="${x+12}" cy="${y+12}" rx="9" ry="7" fill="#0c4aa4"/>`;
    return `<path d="M${x+3} ${y+19}Q${x+10} ${y+1} ${x+21} ${y+19}Z" fill="#0c4aa4"/>`;
  });
  const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">${shapes.join("")}</svg>`;
  const xml=new DOMParser().parseFromString(svg,"image/svg+xml");
  if(xml.documentElement.childNodes.length!==count)throw Error("oracle element count mismatch");
  const bounded=new SvgImportJob(svg,"bounded");
  if(bounded.step(1).pending>2)throw Error("one group turn queued more than two frames");
  bounded.cancel();
  const samples=[];
  for(let n=0;n<11;n++){
    const start=performance.now(),job=new SvgImportJob(svg,"probe"),born=performance.now();
    let turns=0,progress;do{progress=job.step(64);turns++;}while(!progress.done);
    const stepped=performance.now(),document=job.take(),end=performance.now();
    const group=document.layers[0];
    if(group?.kind!=="group"||group.children.length!==count)throw Error("imported layer count mismatch");
    if(n>=2)samples.push({constructorMs:born-start,stepsMs:stepped-born,takeMs:end-stepped,turns,completed:progress.completed});
  }
  console.log(JSON.stringify({count,bytes:Buffer.byteLength(svg),samples}));
}
