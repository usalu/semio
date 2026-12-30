import assert from "node:assert/strict";
import { verifyPagesBootPinV1 } from "./pages-smoke-pin-dec30.mjs";

/** 👆️ Sends one bounded mobile rectangle gesture and always releases an accepted touch. */
export async function mobileRectangleTouchV1(send,box,fixture){
 assert(box&&[box.x,box.y,box.width,box.height].every(Number.isFinite)&&box.width>0&&box.height>0,"Visible canvas required");
 assert(Number.isInteger(fixture.steps)&&fixture.steps>0&&fixture.steps<=64&&[...fixture.start,...fixture.end].every(value=>Number.isFinite(value)&&value>=0&&value<=1),"Invalid touch fixture");
 const point=share=>({x:Math.round(box.x+box.width*(fixture.start[0]+share*(fixture.end[0]-fixture.start[0]))),y:Math.round(box.y+box.height*(fixture.start[1]+share*(fixture.end[1]-fixture.start[1])))});
 await send("touchStart",{touchPoints:[point(0)]});
 try {for(let step=1;step<=fixture.steps;step++)await send("touchMove",{touchPoints:[point(step/fixture.steps)]});}
 finally {await send("touchEnd",{touchPoints:[]});}
}

/** 🔏️ Requires the exact browser-observed release on each mobile navigation. */
export async function mobilePinnedNavigateV1(page,origin,pin,phase,action){
 const manifestUrl=new URL("semio-release.json",origin).href;
 try {
  const [manifest,navigation]=await Promise.all([page.waitForResponse(response=>response.url()===manifestUrl,{timeout:180000}),action()]);
  assert.equal(navigation?.status(),200);await verifyPagesBootPinV1(manifest,origin,pin,phase);
  return navigation;
 }catch(error){throw new Error(`[${phase}] ${manifestUrl}: ${error.message}`,{cause:error});}
}
