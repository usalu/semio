import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import sharp from "sharp";
import cases from "./draw-display-scale-cases-dec30.json" with {type:"json"};
import fixture from "./draw-zoom-detail-fixture-dec30.json" with {type:"json"};
import {displayScaleAnchorsV1,assertDisplayScaleViewV1} from "./draw-display-scale-oracle-dec30.mjs";

test("four independent screen anchors detect changed CSS camera geometry",async()=>{
 const [width,height]=cases.extent;
 const image=async([dx,dy]:number[])=>{const bytes=Buffer.alloc(width*height*4,255);
  for(const [index,[x,y]] of cases.origins.entries())for(let row=0;row<cases.side;row++)for(let col=0;col<cases.side;col++){
   const at=((y+dy+row)*width+x+dx+col)*4;for(let c=0;c<3;c++)bytes[at+c]=fixture.fiducials[index][c];
  }
  return sharp(bytes,{raw:{width,height,channels:4}}).png().toBuffer();};
 const before=await displayScaleAnchorsV1(await image([0,0])),stable=await displayScaleAnchorsV1(await image(cases.stableShift)),changed=await displayScaleAnchorsV1(await image(cases.changedShift));
 using db=new Database(":memory:");
 const oracle=db.query("select ? + (? - 1)/2.0 as x, ? + (? - 1)/2.0 as y").get(cases.origins[0][0],cases.side,cases.origins[0][1],cases.side) as {x:number;y:number};
 expect(before.anchors[0]).toEqual([oracle.x,oracle.y]);
 expect(assertDisplayScaleViewV1(before,stable)).toHaveLength(4);
 expect(()=>assertDisplayScaleViewV1(before,changed)).toThrow("CSS reference geometry changed");
 expect(()=>assertDisplayScaleViewV1(before,{...stable,width:41})).toThrow();
});
