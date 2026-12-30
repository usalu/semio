import assert from "node:assert/strict";

/** 🪪️ Refuses an implicit or different publication identity. */
export function requireSiteIdV1(expected:string,actual:string):string{assert.match(expected,/^[a-f0-9]{16}$/u);assert.equal(actual,expected,"Site identity differs");return expected;}

/** 📍️ Produces visible viewport touch points from neutral CSS-pixel offsets. */
export function touchPointsV1(center:Readonly<{x:number;y:number}>,offsets:readonly (readonly number[])[],viewport:Readonly<{width:number;height:number}>):readonly {x:number;y:number}[]{
 assert(Number.isFinite(center.x)&&Number.isFinite(center.y)&&Number.isFinite(viewport.width)&&Number.isFinite(viewport.height)&&viewport.width>0&&viewport.height>0);assert(offsets.length>0);
 return offsets.map(offset=>{assert.equal(offset.length,2);const [x,y]=offset;assert(Number.isFinite(x)&&Number.isFinite(y));const point={x:center.x+x!,y:center.y+y!};assert(point.x>=0&&point.x<viewport.width&&point.y>=0&&point.y<viewport.height,"Touch point outside viewport");return point});
}
