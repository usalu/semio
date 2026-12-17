import assert from "node:assert/strict";
import { plugin } from "bun";
import { dirname, join } from "node:path";

const target = join(import.meta.dir, "🔬️raster-browser-workflow.ts");
let source = await Bun.file(target).text();
const scope = '    if (process.env.RASTER_CHECK_MASK_WAND === "1") {';
const start = source.indexOf('      const near = await waitForCanvasColor(surface, [32, 120, 80]);', source.indexOf(scope));
const end = source.indexOf('      await editor.press("ControlOrMeta+d");', start);
assert.equal(source.split(scope).length, 2);
assert(start > source.indexOf(scope) && end > start && end - start < 1700);
source = source.slice(0, start) + `
      const image = surface.locator("canvas").first();
      const bounds = await image.boundingBox();
      assert(bounds);
      const rendered = await sharp(await image.screenshot({ animations: "disabled", scale: "css" })).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      const colors = [[23, 120, 80], [32, 120, 80], [230, 215, 200]];
      let x0=rendered.info.width, x1=-1, y0=rendered.info.height, y1=-1;
      for(let y=0;y<rendered.info.height;y++)for(let x=0;x<rendered.info.width;x++){
        const i=(y*rendered.info.width+x)*4;
        if(!colors.some(rgb=>rgb.every((v,c)=>Math.abs(rendered.data[i+c]!-v)<=3)))continue;
        x0=Math.min(x0,x); x1=Math.max(x1,x); y0=Math.min(y0,y); y1=Math.max(y1,y);
      }
      assert(x1-x0>=15&&y1-y0>=15,"Independent image bounds must be visible");
      const imageEdges={
        left:bounds.x+x0*bounds.width/rendered.info.width,
        right:bounds.x+(x1+1)*bounds.width/rendered.info.width,
        top:bounds.y+y0*bounds.height/rendered.info.height,
        bottom:bounds.y+(y1+1)*bounds.height/rendered.info.height,
      };
      const selectionAtBothRegions = async (selected: boolean) => {
        const handle=await page.waitForFunction(({selector,imageEdges,selected})=>{
          const overlay=document.querySelector<HTMLCanvasElement>(selector+' canvas[aria-hidden="true"]');
          const context=overlay?.getContext("2d");if(!overlay||!context)return false;
          const b=overlay.getBoundingClientRect(),data=context.getImageData(0,0,overlay.width,overlay.height).data;
          const left={black:0,white:0},right={black:0,white:0};
          let total=0;
          for(let y=0;y<overlay.height;y++)for(let x=0;x<overlay.width;x++){
            const i=(y*overlay.width+x)*4;if(data[i+3]!<250)continue;
            const key=data[i]!<6&&data[i+1]!<6&&data[i+2]!<6?"black":data[i]!>249&&data[i+1]!>249&&data[i+2]!>249?"white":null;
            if(key===null)continue;total++;
            const px=b.left+b.width*x/overlay.width,py=b.top+b.height*y/overlay.height;
            if(py<imageEdges.top-5||py>imageEdges.bottom+5)continue;
            if(Math.abs(px-imageEdges.left)<=5)left[key]++;
            if(Math.abs(px-imageEdges.right)<=5)right[key]++;
          }
          return (selected?(left.black>0&&left.white>0&&right.black>0&&right.white>0):total===0)?{left,right,total}:false;
        },{selector:composite,imageEdges,selected},{timeout:60_000});
        console.log("[MASK WAND OUTLINE]",selected,await handle.jsonValue());
        await handle.dispose();
      };
` + source.slice(end);
const clear = '      await editor.press("ControlOrMeta+d");\n      await selectionAtBothRegions(false);\n      await editor.press("g");';
assert.equal(source.split(clear).length, 2);
source = source.replace(clear,'      await editor.press("g");');
const tail = '    assert.deepEqual((await png(page)).data, before.data, "Mask fill undo must restore the visible image");';
assert.equal(source.split(tail).length, 2);
source = source.replace(tail, tail + `
    if (process.env.RASTER_MASK_WAND_ONLY === "1") {
      const expectedHidden=Buffer.alloc(before.data.length);
      assert.deepEqual(masked.data,expectedHidden,"Selected uniform mask must clear the full PNG");
      await action(page,"redo");
      assert.deepEqual((await png(page)).data,expectedHidden,"Mask fill Redo must match the full transparent PNG");
      assert.deepEqual(errors,[]);
      console.log("[MASK WAND] exact opaque mask selection, full clear, Undo and Redo passed");
      await browser.close();
      await rm(downloadsPath,{recursive:true,force:true});
      process.exit(0);
    }
`);
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
if (process.argv.includes("--check")) {
  console.log("Mask Wand contour and exact-pixel scenario anchors verified");
  process.exit(0);
}
await plugin({
  name: "raster-mask-wand-contour",
  setup(builder) {
    builder.onLoad({filter: /raster-browser-workflow[.]ts$/}, () => ({
      contents: source, loader: "ts", resolveDir: dirname(target),
    }));
  },
});
await import(target);
