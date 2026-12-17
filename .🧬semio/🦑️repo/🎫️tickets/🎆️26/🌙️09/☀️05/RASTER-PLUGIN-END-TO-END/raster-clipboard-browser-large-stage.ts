  {
    assert.deepEqual([source.info.width,source.info.height],[512,512]);
    const menu=async(label:string)=>{
      const command=page.getByRole("button",{name:"Command",exact:true}).filter({visible:true}).first();
      if(await command.isVisible()){if(await command.getAttribute("aria-pressed")!=="true")await command.click()}else await unfoldActionsRail(page);
      const row=page.getByText(label,{exact:true}).filter({visible:true}).first();
      if(!(await row.isVisible()))await page.getByText("Edit",{exact:true}).filter({visible:true}).first().click();
      await row.waitFor({state:"visible",timeout:15000});
      await row.click();
      if(label==="Paste"){const execute=page.getByRole("button",{name:"Execute",exact:true}).filter({visible:true}).last();await pressActionRow(execute);}
      console.log("[CLIPBOARD MENU]",label);
    };
    const started=performance.now();
    await menu("Copy");
    await page.waitForFunction(()=>Array.isArray((globalThis as any).__rasterClipboardFragment?.packBytes),null,{timeout:150000});
    const fragment=await page.evaluate(()=>(globalThis as any).__rasterClipboardFragment);
    assert(fragment.packBytes.length<=524288,"the compressed clipboard remains inside the mounted release share");
    const geometry=JSON.parse(fragment.dslText);
    assert.deepEqual([geometry.width,geometry.height,...geometry.origin],[512,512,0,0]);
    const decoded=await sharp(Buffer.from(fragment.packBytes)).raw().toBuffer({resolveWithObject:true});
    assert.deepEqual([decoded.info.width,decoded.info.height,decoded.info.channels],[512,512,4]);
    assert.deepEqual(decoded.data,source.data,"independent full-frame compressed clipboard PNG");
    console.log("[STAGE] Large clipboard copy exact",{elapsedMs:Math.round(performance.now()-started),encodedBytes:fragment.packBytes.length});
    if(process.env.RASTER_CANCEL_LARGE_PASTE==="1"){
      await menu("Paste");
      const cancel=page.getByRole("button",{name:/^(Cancel|Stop) .*Paste/i}).filter({visible:true}).first();
      if(!(await cancel.isVisible()))await page.getByRole("button",{name:/^(Tasks|Tasks \d+)$/i}).filter({visible:true}).first().click({timeout:15000});
      await cancel.waitFor({timeout:30000});
      const taskId=await cancel.getAttribute("data-semio-task-manager-cancel");
      assert(taskId,"Paste must expose its exact active task");
      const cancelled=performance.now();
      await cancel.click();
      await page.locator(`[data-semio-task-manager-cancel="${taskId}"]`).waitFor({state:"detached",timeout:120000});
      const layers=JSON.parse((await surface.getAttribute("data-layers-json"))??"[]");
      assert(!layers.some((layer:any)=>layer.name==="Pasted Image"));
      assert.deepEqual((await png(page)).data,before.data,"cancelled paste preserves the exact image");
      console.log("[STAGE] Large paste cancellation settled",Math.round(performance.now()-cancelled));
    }
    const pasteStarted=performance.now();
    if(process.env.RASTER_LARGE_PASTE_KEYBOARD==="1"){
      await surface.getByRole("application",{name:"Image editor"}).focus();
      await page.keyboard.press("ControlOrMeta+v");
      console.log("[CLIPBOARD MENU] Keyboard Paste");
    }else await menu("Paste");
    const observePaste=async()=>console.log("[CLIPBOARD LARGE PASTE STATE]",Math.round(performance.now()-pasteStarted),JSON.stringify(await page.evaluate(()=>({
      notices:[...document.querySelectorAll('[role="alert"],[role="status"],[data-notice-code]')].map(e=>[e.getAttribute("data-notice-code"),e.textContent?.trim()]).filter(row=>row[1]),
      tasks:[...document.querySelectorAll('[data-semio-task-manager-cancel]')].map(e=>({id:e.getAttribute("data-semio-task-manager-cancel"),body:e.parentElement?.parentElement?.textContent?.trim()})),
    }))).slice(0,4500));
    const interval=setInterval(()=>{void observePaste().catch(()=>undefined)},7000);
    try{
      await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Pasted Image"),composite,{timeout:150000});
      console.log("[STAGE] Large clipboard Paste applied",Math.round(performance.now()-pasteStarted));
    }catch(error){await observePaste();throw error;}finally{clearInterval(interval);}
    assert.deepEqual((await png(page)).data,before.data,"large paste preserves the exact image");
    await action(page,"undo");
    await page.waitForFunction(selector=>!JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Pasted Image"),composite,{timeout:90000});
    assert.deepEqual((await png(page)).data,before.data,"large paste Undo preserves the exact image");
    assert.deepEqual(errors,[]);
    console.log("[STAGE] Large compressed public clipboard, Paste and Undo passed");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
