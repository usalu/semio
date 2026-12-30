import {test,expect} from "bun:test";
import {createRequire} from "node:module";
import {readFileSync,existsSync} from "node:fs";
import {join} from "node:path";
import {estimateZoomV1,isZoomInV1} from "./🧪️remodel-live-journey/📜️zoom-scale.mjs";
const PNG=createRequire((process.env.SEMIO_PLAYGROUND_COPY??process.env.HOME+"/.rb/pg")+"/package.json")("pngjs").PNG;
const decode=path=>PNG.sync.read(readFileSync(path));
const compare=(a,b)=>{expect([a.width,a.height]).toEqual([b.width,b.height]);return estimateZoomV1(a.data,b.data,a.width,a.height);};
test("unchanged PNG is rejected while a scaled feature is accepted",()=>{
 const a=new PNG({width:200,height:200});for(let y=0;y<200;y++)for(let x=0;x<200;x++){const i=(y*200+x)*4,v=x>70&&x<120&&y>65&&y<130?(x*7+y*13)%180:220;a.data[i]=v;a.data[i+1]=v;a.data[i+2]=v;a.data[i+3]=255;}
 const b=new PNG({width:200,height:200});for(let y=0;y<200;y++)for(let x=0;x<200;x++){const sx=Math.round(100+(x-100)/1.22),sy=Math.round(100+(y-100)/1.22),i=(y*200+x)*4,j=(sy*200+sx)*4;for(let c=0;c<4;c++)b.data[i+c]=a.data[j+c];}
 const original=PNG.sync.read(PNG.sync.write(a)),scaled=PNG.sync.read(PNG.sync.write(b));expect(isZoomInV1(compare(original,original))).toBe(false);const result=compare(original,scaled);expect(isZoomInV1(result)).toBe(true);expect(result.scale).toBeCloseTo(1.22,2);expect(isZoomInV1(compare(scaled,original))).toBe(false);
});
for(const [name,dir] of [["WebKit","wheel-diagnostic"],["Chrome","release-1226/verified-shell-chromium-model-colors"]]){
 const folder=join(import.meta.dir,"🗑️generated",dir);
 if(existsSync(join(folder,"wheel-before.png")))test(name+" actual PNG pair measures zoom-in and rejects unchanged",()=>{const before=decode(join(folder,"wheel-before.png")),after=decode(join(folder,"wheel-after.png"));const result=compare(before,after);expect(isZoomInV1(result)).toBe(true);expect(isZoomInV1(compare(before,before))).toBe(false);console.log(name,JSON.stringify(result));});
}
