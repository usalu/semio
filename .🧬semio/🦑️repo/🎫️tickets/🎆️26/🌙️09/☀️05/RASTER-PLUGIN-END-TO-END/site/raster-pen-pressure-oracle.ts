import sharp from "sharp";
import cases from "../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/🧪️tests/🧫️fixtures/🔣️.json";

/** 🖊️ Uses Sharp's SVG renderer for interior pressure-size probes. */
export async function pressureSamplesV1(name:string):Promise<Map<string,number>>{
 const row=cases.cases.find(value=>value.name===name);if(!row)throw Error("Unknown pressure fixture");
 const [a,b]=row.points as [[number,number],[number,number]];
 const width=row.size*row.pressures[0]!/255;
 const svg='<svg xmlns="http://www.w3.org/2000/svg" width="32" height="17"><line x1="'+a[0]+'" y1="'+a[1]+'" x2="'+b[0]+'" y2="'+b[1]+'" stroke="black" stroke-width="'+width+'" stroke-linecap="round"/></svg>';
 const raw=await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
 return new Map([["14,8",raw[(8*32+14)*4+3]!],["14,12",raw[(12*32+14)*4+3]!]]);
}
