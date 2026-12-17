  {
    const layers=async()=>JSON.parse((await surface.getAttribute("data-layers-json"))??"[]");
    const originalLayers=await layers();
    const truncated=sourcePng.subarray(0,24);
    await assert.rejects(()=>sharp(truncated).raw().toBuffer(),"Sharp must reject the truncated PNG");
    const [chooser]=await Promise.all([page.waitForEvent("filechooser"),action(page,"importPng")]);
    await chooser.setFiles({name:"truncated.png",mimeType:"image/png",buffer:truncated});
    const fault=page.locator('[role="alert"],[data-notice-code],[role="status"]').filter({hasText:/error|failed|invalid|unsupported|fault|could not|unable/i}).first();
    await fault.waitFor({state:"attached",timeout:90000});
    console.log("[MALFORMED IMPORT FAULT]",await fault.textContent());
    assert.deepEqual(await layers(),originalLayers,"Rejected import must preserve layer state");
    assert.deepEqual((await png(page)).data,before.data,"Rejected import must preserve all pixels");
    await action(page,"undo");
    await page.waitForFunction(selector=>!JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((x:any)=>x.name==="Imported Image"),composite,{timeout:90000});
    await action(page,"redo");await waitForImportedAsset(page,originalAsset);assert.deepEqual((await png(page)).data,before.data,"Undo/Redo after refusal restores prior image");
    const prior=(await layers()).find((x:any)=>x.name==="Imported Image");assert(prior?.id);
    const [valid]=await Promise.all([page.waitForEvent("filechooser"),action(page,"importPng")]);
    await valid.setFiles({name:"valid.png",mimeType:"image/png",buffer:sourcePng});
    await page.waitForFunction(({selector,id})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((x:any)=>x.name==="Imported Image"&&x.id!==id),{selector:composite,id:prior.id},{timeout:90000});
    assert.deepEqual((await png(page)).data,before.data,"Valid import preserves exact opaque source pixels");
    await action(page,"undo");await page.waitForFunction(({selector,id})=>!JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((x:any)=>x.name==="Imported Image"&&x.id!==id),{selector:composite,id:prior.id},{timeout:90000});
    assert.deepEqual((await png(page)).data,before.data,"Undo valid edit preserves original pixels");
    console.log("[STAGE] Truncated PNG refusal, original history and valid import passed");await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
