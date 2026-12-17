  {
    assert.deepEqual([source.info.width,source.info.height],[32,32]);
    const editor=surface.getByRole("application",{name:"Image editor"}),ox=16,oy=16;
    const expectedCrop=Buffer.alloc(7*5*4);
    for(let y=0;y<5;y++){const start=((oy+y)*source.info.width+ox)*4;source.data.copy(expectedCrop,y*7*4,start,start+7*4);}
    const expectedPaste=Buffer.from(before.data);
    const menu=async(name:string)=>{
      const command=page.getByRole("button",{name:"Command",exact:true}).filter({visible:true}).first();
      if(await command.isVisible()){if(await command.getAttribute("aria-pressed")!=="true")await command.click()}else await unfoldActionsRail(page);
      const row=page.getByText(name,{exact:true}).filter({visible:true}).first();
      if(!(await row.isVisible()))await page.getByText("Edit",{exact:true}).filter({visible:true}).first().click();
      await row.waitFor({state:"visible",timeout:15000});await row.click();
    };
    const readPng=async()=>{
      const bytes=await page.evaluate(async()=>{const items=await navigator.clipboard.read();const item=items.find(item=>item.types.includes("image/png"));return item?Array.from(new Uint8Array(await (await item.getType("image/png")).arrayBuffer())):null});
      assert(bytes,"System clipboard must expose image/png");
      const decoded=await sharp(Buffer.from(bytes)).ensureAlpha().raw().toBuffer({resolveWithObject:true});
      assert.deepEqual([decoded.info.width,decoded.info.height],[7,5]);
      assert.deepEqual(decoded.data,expectedCrop,"System PNG must equal independent source selection including alpha");
    };
    const waitWrite=async(count:number)=>page.waitForFunction(count=>(globalThis as any).__rasterSystemPngWrites>=count,count,{timeout:90000});
    await editor.focus();await page.keyboard.press("m");await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});
    for(let i=0;i<6;i++)await page.keyboard.press("Shift+ArrowRight");
    for(let i=0;i<4;i++)await page.keyboard.press("Shift+ArrowDown");
    await page.keyboard.press("Enter");await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:30000});
    await editor.focus();await page.keyboard.press("ControlOrMeta+c");await waitWrite(1);await readPng();
    assert.deepEqual((await png(page)).data,before.data,"Keyboard Copy preserves source");
    await menu("Copy");await waitWrite(2);await readPng();
    assert.deepEqual((await png(page)).data,before.data,"Menu Copy preserves source");
    await editor.focus();await page.keyboard.press("ControlOrMeta+v");
    const waitLayer=async(present:boolean)=>page.waitForFunction(({selector,present})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Pasted Image")===present,{selector:composite,present},{timeout:90000});
    await waitLayer(true);
    const layers=JSON.parse((await surface.getAttribute("data-layers-json"))??"[]"),pasted=layers.find((layer:any)=>layer.name==="Pasted Image");
    assert.deepEqual([pasted.width,pasted.height],[7,5]);assert.deepEqual(pasted.transform,{a:1,b:0,c:0,d:1,x:3.5,y:2.5});
    assert.deepEqual((await png(page)).data,expectedPaste,"Keyboard Paste remains in original position");
    await action(page,"undo");await waitLayer(false);assert.deepEqual((await png(page)).data,before.data,"Undo removes pasted layer");
    await action(page,"redo");await waitLayer(true);assert.deepEqual((await png(page)).data,expectedPaste,"Redo restores pasted layer");
    assert.deepEqual(errors,[]);console.log("[STAGE] Native browser clipboard PNG keyboard and menu Copy, Paste and history passed");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }