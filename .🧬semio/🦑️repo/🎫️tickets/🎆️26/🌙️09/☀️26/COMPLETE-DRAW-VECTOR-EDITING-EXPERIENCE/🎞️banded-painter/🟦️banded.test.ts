/** 🎞️ Painting in row bands gives the pixels of painting in one piece, at band heights of 1, 7, 64 and the full image.
 * Copied to `📷️raster/🧪️tests/🎞️bands/🟦️.ts` (fixture beside the raster fixtures) once the edits are applied. */
import {test,expect} from "bun:test";
import {stock} from "../../../🎨️paint/🧪️tests/🎟️funding/🟦️.ts";
import {RasterSceneJob,type RasterSceneInput} from "../../🟦️.ts";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🎞️bands/🔣️.json";

const input=():RasterSceneInput=>({...fixture.input,assets:fixture.input.assets.map(asset=>({id:asset.id,image:{...asset.image,pixels:new Uint8Array(asset.image.pixels)}})),nodes:fixture.input.nodes}) as unknown as RasterSceneInput;
function painted(value:RasterSceneInput):Uint8Array{const job=new RasterSceneJob(value);while(!job.advance(4096,stock(4096)).done){}return job.result().pixels;}

for(const rows of fixture.bandRows)test("bands of "+rows+" rows equal one piece",()=>{
 const{width,height}=fixture.input,whole=painted(input()),banded=new Uint8Array(whole.length);
 expect(whole.some((value,at)=>at%4===3&&value>0)).toBe(true);
 for(let top=0;top<height;top+=rows)banded.set(painted({...input(),rows:[top,Math.min(rows,height-top)]}),top*width*4);
 let differing=0,first=-1;for(let at=0;at<whole.length;at++)if(whole[at]!==banded[at]){differing++;if(first<0)first=at;}
 expect({differing,x:first<0?-1:(first>>2)%width,y:first<0?-1:Math.floor((first>>2)/width)}).toEqual({differing:0,x:-1,y:-1});
});
