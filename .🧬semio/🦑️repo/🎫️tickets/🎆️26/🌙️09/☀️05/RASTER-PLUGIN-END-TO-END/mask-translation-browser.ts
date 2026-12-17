import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import assert from "node:assert/strict";
const root=import.meta.dir, target=join(root,"🔬️raster-browser-workflow.ts");
const fixture=JSON.parse(await readFile(join(root,"mask-toggle-browser-fixture.json"),"utf8"));
let source=await readFile(target,"utf8");
const anchor='  if (process.env.RASTER_CHECK_MASK === "1") {';
assert.equal(source.split(anchor).length,2,"Mask workflow anchor changed");
source=source.replace(anchor,`
  {
    const maskFixture=${JSON.stringify(fixture)};
    assert.deepEqual([source.info.width,source.info.height],[maskFixture.imageSize,maskFixture.imageSize]);
    await editor.focus();await page.keyboard.press("m");
    await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});
    for(let i=1;i<maskFixture.selectionWidth;i++)await page.keyboard.press("Shift+ArrowRight");
    for(let i=1;i<maskFixture.selectionHeight;i++)await page.keyboard.press("Shift+ArrowDown");
    await page.keyboard.press("Enter");
    await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:30000});
    const inspection=page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first();
    await inspection.click();await page.getByRole("button",{name:"Mask From Selection",exact:true}).click();
    const maskState=()=>surface.evaluate(element=>(JSON.parse(element.getAttribute("data-layers-json")??"[]") as any[]).find(layer=>layer.name==="Imported Image")?.mask);
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.imageKey),composite,{timeout:30000});
    const firstMask=await maskState();console.log("[MASK INITIAL]",firstMask);
    await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    const target=page.getByRole("combobox",{name:"Edit target",exact:true}).filter({visible:true}).first();
    if(!(await target.isVisible())){const rail=page.getByRole("button",{name:"Tool",exact:true});if(await rail.getAttribute("aria-pressed")!=="true")await rail.click();const bucket=page.getByRole("tab",{name:"Bucket",exact:true});if(await bucket.getAttribute("aria-selected")!=="true")await bucket.click();}
    await target.click();await page.getByRole("option",{name:"Mask",exact:true}).click();
    await target.and(page.locator('[data-published-value="mask"]')).waitFor({timeout:30000});
    const slider=page.getByRole("slider",{name:"Mask value",exact:true});await slider.press("Home");await slider.and(page.locator('[aria-valuenow="0"]')).waitFor({timeout:30000});for(let i=1;i<=32;i++){await slider.press("ArrowRight");await slider.and(page.locator('[aria-valuenow="'+i+'"]')).waitFor({timeout:30000});}
    const alpha=Number(await slider.getAttribute("aria-valuenow"));console.log("[MASK VALUE]",alpha);
    const tool=page.getByRole("button",{name:"Tool",exact:true,pressed:true});if(await tool.isVisible())await tool.click();
    await editor.focus();await page.keyboard.press("g");await surface.and(page.locator('[data-scene-utility="paintBucket"]')).waitFor({timeout:15000});
    await page.keyboard.press("Enter");
    await page.waitForFunction(({selector,key})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.imageKey&&layer.mask.imageKey!==key),{selector:composite,key:firstMask.imageKey},{timeout:30000});
    await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:30000});
    const updatedMask=await maskState();const asset=await page.evaluate(key=>(globalThis as any).__maskProbeAssets?.[key],updatedMask.imageKey);
    assert(asset?.data,"Mask bytes must be visible to the editor");
    const maskRaw=await sharp(Buffer.from(asset.data,"base64")).ensureAlpha().raw().toBuffer({resolveWithObject:true});
    console.log("[MASK RAW]",{size:[maskRaw.info.width,maskRaw.info.height],center:[...maskRaw.data.subarray((16*32+16)*4,(16*32+17)*4)],outside:[...maskRaw.data.subarray(0,4)]});
    const effectiveAlpha=maskRaw.data[(16*32+16)*4+3]!;assert(effectiveAlpha>0&&effectiveAlpha<255);for(let y=0;y<32;y++)for(let x=0;x<32;x++){const i=(y*32+x)*4,inside=x>=16&&x<23&&y>=16&&y<21;assert.deepEqual([...maskRaw.data.subarray(i,i+4)],[255,255,255,inside?effectiveAlpha:0]);}
    const expectedAlpha=(enabled:boolean,inverted:boolean,dx=0,dy=0)=>{
      const out=Buffer.alloc(before.info.width*before.info.height);
      const ox=Math.floor(source.info.width/2),oy=Math.floor(source.info.height/2);
      for(let y=0;y<source.info.height;y++)for(let x=0;x<source.info.width;x++){
        const inside=x>=ox+dx&&x<ox+dx+maskFixture.selectionWidth&&y>=oy+dy&&y<oy+dy+maskFixture.selectionHeight;
        const mask=inside?effectiveAlpha:0;out[(top+y)*before.info.width+left+x]=enabled?(inverted?255-mask:mask):255;
      }return out;
    };
    const check=async(label:string,enabled:boolean,inverted:boolean,dx=0,dy=0)=>{
      const actual=await png(page);
      const decoded=await sharp(actual.data,{raw:{width:actual.info.width,height:actual.info.height,channels:4}}).extractChannel(3).raw().toBuffer();
      const expected=expectedAlpha(enabled,inverted,dx,dy),diff=[];let mismatch=0,nonzero=0;for(let i=0;i<decoded.length;i++){if(decoded[i])nonzero++;if(decoded[i]!==expected[i]){mismatch++;if(diff.length<20)diff.push({x:i%before.info.width-left,y:Math.floor(i/before.info.width)-top,actual:decoded[i],expected:expected[i]});}}console.log("[MASK ALPHA DIFF]",{label,mismatch,nonzero,diff});assert(decoded.equals(expected),label+" alpha");
      console.log("[MASK CHECK]",{label,enabled,inverted,alpha,sha256:createHash("sha256").update(decoded).digest("hex")});
      return actual.data;
    };
    const checkFull=async(label:string,dx:number,dy:number)=>{
      const actual=await check(label,true,false,dx,dy);
      const expected=Buffer.alloc(before.data.length), alpha=expectedAlpha(true,false,dx,dy);
      for(let i=0;i<alpha.length;i++) if(alpha[i]) { expected[i*4]=23;expected[i*4+1]=120;expected[i*4+2]=80;expected[i*4+3]=alpha[i]!; }
      assert.deepEqual(actual,expected,label+" exact RGBA");
    };
    await checkFull("initial",0,0);await inspection.click();
    const layerState=()=>surface.evaluate(element=>(JSON.parse(element.getAttribute("data-layers-json")??"[]") as any[]).find(layer=>layer.name==="Imported Image"));
    const originalLayer=await layerState(),originalTransform=JSON.stringify(originalLayer.transform);
    const linked=page.getByLabel("Link mask to layer",{exact:true}).filter({visible:true}).first();
    assert(await linked.isEnabled(),"Mask link control must be enabled");await linked.click();
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.linked===false),composite,{timeout:30000});
    assert.equal(JSON.stringify((await layerState()).transform),originalTransform,"Unlink must preserve layer transform");
    await checkFull("unlinked",0,0);
    const xControl=page.locator('input[id$=".maskX.input"]:visible').first(),yControl=page.locator('input[id$=".maskY.input"]:visible').first();
    assert(await xControl.isEnabled()&&await yControl.isEnabled(),"Mask translation controls must be enabled");
    const initial=await maskState(),x=Number(initial.transform.x),y=Number(initial.transform.y);
    await xControl.fill(String(x+3));await xControl.press("Tab");
    await page.waitForFunction(({selector,x})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.transform?.x===x),{selector:composite,x:x+3},{timeout:30000});
    await yControl.fill(String(y+2));await yControl.press("Tab");
    await page.waitForFunction(({selector,y})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.transform?.y===y),{selector:composite,y:y+2},{timeout:30000});
    assert.equal(JSON.stringify((await layerState()).transform),originalTransform,"Mask translation must preserve layer transform");
    await checkFull("translated",3,2);
    await action(page,"undo");await page.waitForFunction(({selector,y})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.transform?.y===y),{selector:composite,y},{timeout:30000});await checkFull("undo y",3,0);
    await action(page,"undo");await page.waitForFunction(({selector,x})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.transform?.x===x),{selector:composite,x},{timeout:30000});await checkFull("undo x",0,0);
    await action(page,"redo");await page.waitForFunction(({selector,x})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.transform?.x===x),{selector:composite,x:x+3},{timeout:30000});await checkFull("redo x",3,0);
    await action(page,"redo");await page.waitForFunction(({selector,y})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.transform?.y===y),{selector:composite,y:y+2},{timeout:30000});await checkFull("redo y",3,2);
    assert.equal(JSON.stringify((await layerState()).transform),originalTransform,"History must preserve layer transform");assert.deepEqual(errors,[]);
    console.log("[STAGE] Unlinked mask translation and history verified");await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
    await check("partial",true,false);await inspection.click();
    const inverse=page.getByLabel("Invert mask",{exact:true}).filter({visible:true}).first();
    const enabled=page.getByLabel("Enable mask",{exact:true}).filter({visible:true}).first();
    await inverse.click();
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.invert===true),composite,{timeout:30000});
    await check("inverted",true,true);await action(page,"undo");
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.invert===false),composite,{timeout:30000});
    await check("undo invert",true,false);await action(page,"redo");
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.invert===true),composite,{timeout:30000});
    await check("redo invert",true,true);await enabled.click();
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.enabled===false),composite,{timeout:30000});
    assert.deepEqual(await check("disabled",false,true),before.data,"Disabled mask restores exact pixels");
    await action(page,"undo");
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.enabled===true),composite,{timeout:30000});
    await check("undo disable",true,true);await action(page,"redo");
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.enabled===false),composite,{timeout:30000});
    await check("redo disable",false,true);await enabled.click();
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.enabled===true),composite,{timeout:30000});
    await check("re-enabled",true,true);assert.deepEqual(errors,[]);
    console.log("[STAGE] Mask invert, toggle, exact alpha, undo and redo passed");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`+anchor);
const bucketStart=source.indexOf('  await page.mouse.click(bucketPoint.x, bucketPoint.y);\n  const filled =');
const bucketEnd=source.indexOf('  console.log("[STAGE] Bucket PNG pixel oracle, undo, and redo passed", { bucketRegions });',bucketStart);
assert(bucketStart>=0&&bucketEnd>bucketStart,"Existing bucket setup changed");
source=source.slice(0,bucketStart)+source.slice(bucketEnd+'  console.log("[STAGE] Bucket PNG pixel oracle, undo, and redo passed", { bucketRegions });'.length);
const routeAnchor='  if (process.env.RASTER_CHECK_WHEEL_ZOOM === "1") {\n    await page.route((url)';
assert.equal(source.split(routeAnchor).length,2,"Renderer capture anchor changed");
source=source.replace(routeAnchor,`
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🖌️Paint2dHost/✍️editing/🟦️.tsx"),async route=>{
    const response=await route.fetch();let body=await response.text();const needle="  const color = brushColor;";
    assert.equal(body.split(needle).length,2);body=body.replace(needle,needle+"\\n  globalThis.__maskProbeAssets = JSON.parse(assetsJson);");
    await route.fulfill({response,body});
  });
`+routeAnchor);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[MASK] anchors and syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the managed React address");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"mask-toggle-probe",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>{console.log("[MASK] diagnostic workflow loaded");return {contents:source,loader:"ts",resolveDir:dirname(target)};});}});
await import(target);
