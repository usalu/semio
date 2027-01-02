import {chromium} from "playwright";
import {readFile} from "node:fs/promises";
const fixture=JSON.parse(await readFile(process.argv[2],"utf8"));
const browser=await chromium.launch({headless:true,executablePath:process.env.CHROMIUM_PATH??chromium.executablePath()});
try {
 const page=await browser.newPage();
 const results=await page.evaluate(fixture=>{
  const tile=document.createElement("canvas");tile.width=fixture.tile.width;tile.height=fixture.tile.height;
  const tc=tile.getContext("2d");tc.putImageData(new ImageData(new Uint8ClampedArray(fixture.tile.samples.flat()),tile.width,tile.height),0,0);
  const canvas=document.createElement("canvas");canvas.width=8;canvas.height=6;const context=canvas.getContext("2d");context.imageSmoothingEnabled=false;
  const pattern=context.createPattern(tile,"repeat");pattern.setTransform(new DOMMatrix(fixture.fill.transform));context.fillStyle=pattern;context.globalAlpha=fixture.fill.opacity;context.fillRect(0,0,8,6);
  return fixture.samples.map(row=>({point:row.point,rgba:Array.from(context.getImageData(Math.floor(row.point[0]),Math.floor(row.point[1]),1,1).data)}));
 },fixture);
 for(let i=0;i<results.length;i++)for(let c=0;c<4;c++)if(Math.abs(results[i].rgba[c]/255-fixture.samples[i].color[c])>1/255+1e-8)throw Error(`canvas sample mismatch ${i}/${c}`);
 console.log(results);
}finally{await browser.close();}
