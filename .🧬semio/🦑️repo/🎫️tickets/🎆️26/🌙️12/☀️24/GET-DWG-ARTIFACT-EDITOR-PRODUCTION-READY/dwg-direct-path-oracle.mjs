import assert from "node:assert/strict";
import {resolve} from "node:path";
import {pathSegmentsToSvgD} from "@semio-tech/framework/2d";
import fixture from "./dwg-direct-path-oracle.json" with {type:"json"};

/** 🧭️ Exploratory gate for ordinary JSON data only; it is not an ownership proof. */
function eligible(segments) {
  return segments.length>0 && segments[0]?.kind==="move" && segments.every(segment =>
    segment.kind==="close" || ((segment.kind==="move"||segment.kind==="line") && Array.isArray(segment.to) && segment.to.length===2 &&
      segment.to.every(value=>typeof value==="number"&&Number.isInteger(value)&&Math.abs(value)<=1048576)));
}

const [{repoPlaywrightBrowsersPath},{browserLaunchOptionsV1,launchBrowserV1}]=await Promise.all([
  import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts")),
  import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts")),
]);
process.env.PLAYWRIGHT_BROWSERS_PATH??=repoPlaywrightBrowsersPath(process.cwd());
const browser=await launchBrowserV1(browserLaunchOptionsV1());
try {
  const page=await browser.newPage({viewport:{width:fixture.width,height:fixture.height}});
  for(const item of fixture.cases) {
    const direct=eligible(item.segments);
    assert.equal(direct,item.eligible,item.id+" gate");
    const svg=pathSegmentsToSvgD(item.segments);
    const result=await page.evaluate(({item,svg,direct,width,height})=>{
      const paint=useDirect=>{
        const canvas=document.createElement("canvas");canvas.width=width;canvas.height=height;
        const ctx=canvas.getContext("2d");if(!ctx)throw Error("2D context required");
        let path,usedDirect=useDirect;
        if(useDirect){
          path=new Path2D();let began=false;
          for(const segment of item.segments){
            if(segment.kind==="close"&&began){path.closePath();continue;}
            if((segment.kind!=="move"&&segment.kind!=="line")||!Array.isArray(segment.to)||segment.to.length!==2||!segment.to.every(value=>typeof value==="number"&&Number.isInteger(value)&&Math.abs(value)<=1048576)||(!began&&segment.kind!=="move")){path=new Path2D(svg);usedDirect=false;break;}
            if(segment.kind==="move")path.moveTo(...segment.to);else path.lineTo(...segment.to);began=true;
          }
        } else path=new Path2D(svg);
        ctx.setTransform(...item.transform);ctx.fillStyle="#2867cf";ctx.strokeStyle="#d25317";ctx.lineWidth=3;ctx.lineCap="round";ctx.lineJoin="miter";ctx.setLineDash([5,3]);
        if(item.draw==="fill")ctx.fill(path,item.rule);
        else if(item.draw==="stroke")ctx.stroke(path);
        else {ctx.clip(path,item.rule);ctx.fillRect(-20,-20,140,140);}
        return {pixels:ctx.getImageData(0,0,width,height).data,usedDirect};
      };
      const a=paint(false),b=paint(true);let differing=0;for(let i=0;i<a.pixels.length;i++)if(a.pixels[i]!==b.pixels[i])differing++;
      return {differing,usedDirect:b.usedDirect};
    },{item,svg,direct,width:fixture.width,height:fixture.height});
    assert.equal(result.usedDirect,item.eligible,item.id+" runtime gate");
    assert.equal(result.differing,0,item.id+" differing byte count");
  }
  console.log("Chromium direct path differential passed "+fixture.cases.length+" cases");
} finally {await browser.close();}
