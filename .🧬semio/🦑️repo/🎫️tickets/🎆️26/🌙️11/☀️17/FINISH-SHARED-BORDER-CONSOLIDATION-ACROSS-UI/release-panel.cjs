const assert=require("node:assert/strict"),fs=require("node:fs"),fixture=require("./release-panel.json");
const source=fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🚀️boot/🟨️.js","utf8").split("let themeTimer;")[0].replace("import.meta.url",JSON.stringify("https://example.test/"));
(async()=>{
 const browser=await require("playwright").chromium.launch({channel:"chromium",args:["--disable-gpu"]});
 try {
  for(const locale of fixture.locales){
   const page=await browser.newPage({locale});
   await page.setContent("<html><body></body></html>");
   await page.addScriptTag({content:'const SITE={text:{en:{},de:{}}};'+source+';view={text:"failed",action:{label:"retry"},alternate:{label:"online"}};render()'});
   for(const width of fixture.widths){
    await page.setViewportSize({width,height:fixture.height});
    const result=await page.evaluate(()=>{
     const region=document.querySelector('[role=region]'),buttons=[...region.querySelectorAll("button,a")];
     const bounds=region.getBoundingClientRect();
     const cells=buttons.map(b=>b.getBoundingClientRect());
     const gaps=cells.slice(1).map((b,i)=>b.left-cells[i].right);
     return {count:cells.length,inside:bounds.top>=0&&bounds.bottom<=innerHeight&&bounds.left>=0&&bounds.right<=innerWidth,gaps};
    });
    console.log(locale,width,result);
    assert.equal(result.count,fixture.controls);
    assert.ok(result.inside&&result.gaps.every(v=>v===0));
    for(const button of await page.locator("button,a").all()){
     await button.focus();
     assert.ok(await button.evaluate(e=>{const box=e.getBoundingClientRect();return box.left>=0&&box.right<=innerWidth;}));
    }
   }
   await page.close();
  }
 }finally{await browser.close()}
})().catch(error=>{console.error(error);process.exitCode=1;});
