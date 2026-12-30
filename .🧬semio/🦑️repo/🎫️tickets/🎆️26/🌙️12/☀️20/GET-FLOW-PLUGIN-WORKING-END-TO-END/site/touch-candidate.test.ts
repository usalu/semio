import { expect, test } from "bun:test";
import { pinchFramesV1 } from "./touch-candidate.ts";
test("pinch expands two distinct touch contacts within a canvas", () => {
  const frames = pinchFramesV1({ x: 10, y: 20, width: 300, height: 300 });
  expect(frames.map(f => f.type)).toEqual(["touchStart", "touchMove", "touchEnd"]);
  expect(frames[0]!.touchPoints).toHaveLength(2);
  expect(frames[1]!.touchPoints[1]!.x - frames[1]!.touchPoints[0]!.x).toBeGreaterThan(frames[0]!.touchPoints[1]!.x - frames[0]!.touchPoints[0]!.x);
  expect(frames[2]!.touchPoints).toEqual([]);
  expect(() => pinchFramesV1({x:0,y:0,width:20,height:20})).toThrow();
});

test("Chrome delivers the two-contact sequence", async () => {
  const { chromium } = await import("playwright");
  const browser = await chromium.launch({channel:"chrome"});
  try {
    const context = await browser.newContext({hasTouch:true,viewport:{width:390,height:844}});
    const page = await context.newPage();
    await page.setContent("<div id=target style=\"width:300px;height:300px;touch-action:none\"></div>");
    await page.evaluate(() => { (window as any).counts=[]; for(const t of ["touchstart","touchmove","touchend"]) document.getElementById("target")!.addEventListener(t,(e:any)=>(window as any).counts.push([e.type,e.touches.length])); });
    const rect = await page.locator("#target").boundingBox();
    const cdp = await context.newCDPSession(page);
    for(const frame of pinchFramesV1(rect!)) await cdp.send("Input.dispatchTouchEvent",frame);
    expect(await page.evaluate(() => (window as any).counts)).toEqual([["touchstart",1],["touchstart",2],["touchmove",2],["touchend",1],["touchend",0]]);
    await context.close();
  } finally { await browser.close(); }
}, 30000);
