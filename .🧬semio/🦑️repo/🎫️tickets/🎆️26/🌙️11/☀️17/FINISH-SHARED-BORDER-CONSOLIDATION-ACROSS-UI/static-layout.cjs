const fs=require("node:fs"),path=require("node:path"),fixture=require("./static-layout.json"),assert=require("node:assert/strict");
const pages={playground:fs.readFileSync(0,"utf8"),ifc:fs.readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html","utf8")};
(async()=>{
  const browser=await require("playwright").chromium.launch({channel:"chromium",args:["--disable-gpu"]});
  try {
    for(const [name,html] of Object.entries(pages)) {
      const page=await browser.newPage();
      await page.route("**/*",route=>route.abort());
      await page.setContent(html.replace(/<script[^>]*>[\s\S]*?<\/script>/g,""));
      if(name==="ifc")await page.evaluate(()=>{
        document.querySelector("#editor").hidden=false;
        for(const button of document.querySelectorAll("button:empty,#filelabel"))button.textContent="Bearbeiten";
      });
      for(const width of fixture.widths) {
        await page.setViewportSize({width,height:640});
        const data=await page.evaluate(selectors=>{
          const gaps=selectors.filter(s=> {
            const e=document.querySelector(s);
            return !e || parseFloat(getComputedStyle(e).gap)>0;
          });
          const [a,b]=document.querySelectorAll(selectors[0]+" button");
          const seam=parseFloat(getComputedStyle(b).borderInlineStartWidth)+parseFloat(getComputedStyle(a).borderInlineEndWidth);
          return {gaps,seam,overflow:document.documentElement.scrollWidth-innerWidth};
        },fixture[name]);
        console.log(name,width,JSON.stringify(data));
        if(data.gaps.length||data.seam!==fixture.seam||data.overflow!==fixture.gap)process.exitCode=1;
      }
    }
  } finally {await browser.close();}
})().catch(error=>{console.error(error);process.exitCode=1;});
