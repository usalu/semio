import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { measureThumbnail } from "./thumbnail-witness.mjs";

const {width,height,bounds,palette,cases} = JSON.parse(readFileSync(new URL("./thumbnail-spatial.cases.json", import.meta.url), "utf8"));
const [left,top,right,bottom]=bounds;
for (const spec of cases) test(spec.id, () => {
    const rgba = new Uint8ClampedArray(width * height * 4);
    for (let y=0;y<height;y++) for(let x=0;x<width;x++) {
        const inside=x>=left && x<right && y>=top && y<bottom;
        const edge=x===left || x===right-1 || y===top || y===bottom-1;
        rgba.set(palette[inside ? (edge ? spec.edge : spec.fill) : "white"], (y*width+x)*4);
    }
    for (const [x,y,color] of spec.edits) rgba.set(palette[color],(y*width+x)*4);
    const observed = measureThumbnail(width,height,rgba);
    assert.deepEqual({ color:observed.color,marked:observed.marked,edgeNeutral:observed.edgeNeutral,interiorMismatch:observed.interiorMismatch }, {
       color:spec.color,marked:spec.marked,edgeNeutral:spec.edgeNeutral,interiorMismatch:spec.interiorMismatch,
    });
});
