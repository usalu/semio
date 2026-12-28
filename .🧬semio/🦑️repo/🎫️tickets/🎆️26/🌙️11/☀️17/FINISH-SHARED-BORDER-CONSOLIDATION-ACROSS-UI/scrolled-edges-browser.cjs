const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const [toggle,driver,theme,cases] = ["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎛️ToggleGroup/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🚗️UiDriver/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎛️ToggleGroup/🧪️tests/wrapped.json"];
async function run(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const ports={"@semio-tech/ui-react": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔘️Button/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🏷️class-name-composition/🟦️.ts\";", "@semio-tech/framework": "export * from \"./🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🟦️.ts\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts\";", "@semio-tech/ui-contract/component": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧬️contract/🌱️values/🔤️text-chunks/🟦️.ts\";"};
 ports["@semio-tech/ui-react"]+=" export {useLabel} from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🏷️Label/🟦️.tsx\";";
 const bundle=await require("esbuild").build({
   stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import {initUiLocaleSync} from "./🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
    initUiLocaleSync(document.documentElement.lang);
    import {createRoot} from "react-dom/client";

    import {SharedBorderRow,SharedBorderRowCell} from "@semio-tech/ui-react";
    const {orientation,wrap,width,height,cellWidth,cellHeight,count}=window.layout;
    createRoot(document.querySelector("main")).render(
      <SharedBorderRow orientation={orientation} wrap={wrap} style={{width,height,overflow:"auto",alignContent:"flex-start"}}>
        {Array.from({length:count},(_,i)=><SharedBorderRowCell key={i} style={{flex:"none",width:orientation==="vertical"?width:cellWidth,height:cellHeight}}>{i}</SharedBorderRowCell>)}
      </SharedBorderRow>
    );
   `},plugins:[{name:"editor-ports",setup(build){
    build.onResolve({filter:/^@semio-tech\//},args=>ports[args.path]?{path:args.path,namespace:"ports"}:undefined);
    build.onLoad({filter:/.*/,namespace:"ports"},args=>({contents:ports[args.path],resolveDir:process.cwd()}));
 }}],bundle:true,format:"esm",external:["node:*","bun","bun:*"],jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try {
  const data=JSON.parse(fs.readFileSync("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/scroll-frames.json","utf8"));
  for(const deviceScaleFactor of data.ratios)for(const row of data.cases){
    const page=await browser.newPage({viewport:{width:360,height:320},deviceScaleFactor});
    await page.setContent('<!doctype html><html lang="en"><body><main></main></body></html>');
    await page.evaluate(layout=>window.layout=layout,{...data,...row});
    await page.addScriptTag({type:"module",content:bundle.outputFiles[0].text});
    const frame=page.locator("[data-shared-border-frame]").first();
    await frame.waitFor({timeout:3000});
    const classes=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
    await page.addStyleTag({content:compiler.build([...new Set(classes)])});
    await page.addStyleTag({content:"[data-shared-border-segment]{stroke:#f00!important}"});
    const sizes=[];
    for(const pos of data.positions){
      await frame.evaluate((el,p)=>{el.scrollTop=(el.scrollHeight-el.clientHeight)*p;el.scrollLeft=(el.scrollWidth-el.clientWidth)*p},pos);
      await page.waitForTimeout(110);
      const result=await frame.evaluate(el=>{
        const vertical=window.layout.axis==="y", start=vertical?"top":"left", end=vertical?"bottom":"right", cross=vertical?"left":"top", far=vertical?"right":"bottom";
        const box=el.getBoundingClientRect(), point=box[cross]+8;
        const cells=[...el.querySelectorAll("[data-shared-border-cell]")].map(c=>c.getBoundingClientRect()).filter(c=>c[cross]<point && point<c[far]);
        const index=cells.findIndex(c=>c[start]>box[start]+1 && c[start]<box[end]-1);
        const lines=[...el.querySelectorAll("[data-shared-border-segment]")].map(l=>l.getBoundingClientRect());
        const seams=lines.filter(l=>Math.abs(l[start]-cells[index][start])<0.7 && l[cross]<point && l[far]>point).length;
        const sample=vertical?[point,cells[index].top]:[cells[index].left,point];
        return {sample,seams,gap:cells[index][start]-cells[index-1][end],offset:vertical?el.scrollTop:el.scrollLeft,size:[el.scrollWidth,el.scrollHeight]};
      });
      console.log(deviceScaleFactor,row.axis,row.wrap,pos,result);
      sizes.push(result.size);
      assert.equal(result.gap,data.gap);
      assert.equal(result.seams,data.seams);
      const [x,y]=result.sample.map(n=>Math.round(n*deviceScaleFactor));
      const pixels=await require("sharp")(await page.screenshot()).extract({left:x-2,top:y-2,width:5,height:5}).removeAlpha().raw().toBuffer();
      assert.ok(pixels.some((red,i)=>i%3===0 && red>pixels[i+1]+45 && red>pixels[i+2]+45),"no visible divider");
      assert.equal(result.offset>0,pos>0);
      assert.deepEqual(result.size,sizes[0]);
    }
    await frame.evaluate(el=>{el.scrollTop=el.scrollHeight;el.scrollLeft=el.scrollWidth});
    await page.waitForTimeout(100);
    await frame.evaluate(el=>[...el.querySelectorAll("[data-shared-border-cell]")].slice(1).forEach(item=>item.remove()));
    await page.waitForTimeout(140);
    const rest=await frame.evaluate(el=>[el.scrollTop,el.scrollLeft,el.scrollHeight-el.clientHeight,el.scrollWidth-el.clientWidth]);
    assert.deepEqual(rest,[0,0,0,0]);
    await page.close();
  }
 } finally {await browser.close()}
}
run().catch(error=>{console.error(error);process.exitCode=1;});
