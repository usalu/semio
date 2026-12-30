import {expect,test} from "bun:test";
import {verifyRasterBlendPreviewV1} from "./raster-blend-preview-gate.ts";
import {blendPreviewOracleV1} from "./raster-blend-preview-oracle.ts";
test("blend preview fixture agrees with Sharp",blendPreviewOracleV1);
test("packed gate exports a callable workflow",()=>expect(typeof verifyRasterBlendPreviewV1).toBe("function"));

test("packed blend scenario is opt-in",async()=>{
 const {rasterReleaseScenarioNamesV1}=await import("./raster-release-browser.ts"),before=process.env.RASTER_BLEND_PREVIEW;
 try{delete process.env.RASTER_BLEND_PREVIEW;expect(rasterReleaseScenarioNamesV1()).not.toContain("Blend mode live preview and history");process.env.RASTER_BLEND_PREVIEW="1";expect(rasterReleaseScenarioNamesV1()).toContain("Blend mode live preview and history");}
 finally{if(before===undefined)delete process.env.RASTER_BLEND_PREVIEW;else process.env.RASTER_BLEND_PREVIEW=before;}
});
