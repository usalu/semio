const fs = require("node:fs");
const path = require("node:path");
const sharp = require("sharp");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "sparse-thumbnail.json"), "utf8"));
function fitted(w, h) { const n = Math.max(w, h); const fit = x => Math.min(law.side, Math.max(1, Math.floor((x * law.side * 2 + n) / (n * 2)))); return [fit(w), fit(h)]; }
async function main() {
 let checks = 0;
 for (const test of law.cases) {
  const pixels = Buffer.alloc(test.width * test.height * 4);
  if (test.fill) for (let at=0; at<pixels.length; at+=4) Buffer.from(test.fill).copy(pixels, at);
  for (const point of test.pixels || []) Buffer.from(point.rgba).copy(pixels, (point.y * test.width + point.x) * 4);
  const [columns, rows] = fitted(test.width, test.height), left = (law.side-columns)>>1, top = (law.side-rows)>>1;
  async function cell(x,y) {
   const column=x-left,row=y-top;if(column<0||column>=columns||row<0||row>=rows)return {max:0, first:null};
   const x0=Math.floor(column*test.width/columns),x1=Math.ceil((column+1)*test.width/columns),y0=Math.floor(row*test.height/rows),y1=Math.ceil((row+1)*test.height/rows);
   const options={raw:{width:test.width,height:test.height,channels:4}},region={left:x0,top:y0,width:x1-x0,height:y1-y0};
   const raw=await sharp(pixels,options).extract(region).raw().toBuffer();const stats=await sharp(raw,{raw:{width:region.width,height:region.height,channels:4}}).stats();let first=null;
   for(let at=0;at<raw.length;at+=4)if(raw[at+3]&&raw[at+3]===stats.channels[3].max){first=[...raw.subarray(at,at+4)];break;}
   return {max:stats.channels[3].max,first};
  }
  for(const expected of test.cells){const actual=await cell(expected.x,expected.y);if(actual.max===0||!actual.first)throw Error(test.id+" missing occupied cell");if(actual.first.slice(0,3).some((n,i)=>n!==expected.rgba[i]))throw Error(test.id+" colour mismatch");const alpha=test.fill?actual.first[3]:Math.min(actual.first[3],law.fallbackAlphaCap);if(!test.baselineAlpha&&alpha!==expected.rgba[3])throw Error(test.id+" fallback alpha mismatch");checks++;}
  for(const [x,y] of test.empty){const actual=await cell(x,y);if(actual.max!==0)throw Error(test.id+" unexpected occupied cell");checks++;}
 }
 process.stdout.write(checks+" sparse thumbnail occupancy and most-opaque colour checks passed with sharp\n");
}
main().catch(error=>{console.error(error);process.exitCode=1;});
