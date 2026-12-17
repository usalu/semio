  {
    const editor = surface.getByRole("application",{name:"Image editor"});
    const command = page.getByRole("button",{name:"Command",exact:true}).filter({visible:true}).first();
    if (await command.isVisible()) {
      if (await command.getAttribute("aria-pressed") !== "true") await command.click();
    } else await unfoldActionsRail(page);
    const copy = page.getByText("Copy",{exact:true}).filter({visible:true}).first();
    if (!(await copy.isVisible())) await page.getByText("Edit",{exact:true}).filter({visible:true}).first().click();
    await copy.click();
    await page.waitForFunction(() => Array.isArray((globalThis as any).__rasterClipboardFragment?.packBytes),null,{timeout:90000});
    const panel = await artifactLayer(page,"Imported Image");
    await panel.row.getByRole("button",{name:"Imported Image",exact:true}).click();
    await panel.panel.click();
    await page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
    await page.getByLabel("Visible",{exact:true}).filter({visible:true}).first().click();
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.visible===false),composite,{timeout:30000});
    const hidden=(await png(page)).data;
    assert.equal(hidden.some((byte:number)=>byte!==0),false,"Hidden source leaves an empty document");
    const paged=process.env.RASTER_SYSTEM_PNG_PAGED==="1";
    const width=paged?320:6,height=paged?320:4;
    const external=Buffer.alloc(width*height*4);
    let random=0x5eeda123;
    for(let i=0;i<width*height;i++){
      if(paged){for(let c=0;c<3;c++){random^=random<<13;random^=random>>>17;random^=random<<5;external[i*4+c]=random&255;}external[i*4+3]=255;continue;}
      if(i%5===1)continue;
      external.set([(i*11+45)%256,(i*29+12)%256,(i*7+210)%256,255],i*4);
    }
    const bytes=await sharp(external,{raw:{width,height,channels:4}}).png().toBuffer();
    if(paged){assert(bytes.length>=300*1024&&bytes.length<=400*1024,"PNG must exercise paged ingress");console.log("[SYSTEM PNG PAGED]",JSON.stringify({bytes:bytes.length,width,height}));}
    const decoded=await sharp(bytes).raw().toBuffer({resolveWithObject:true});
    assert.deepEqual(decoded.data,external);
    const expected=Buffer.alloc(hidden.length);
    const offsetX=(before.info.width-width)/2,offsetY=(before.info.height-height)/2;
    for(let y=0;y<height;y++)external.copy(expected,((offsetY+y)*before.info.width+offsetX)*4,y*width*4,(y+1)*width*4);
    await editor.focus();
    const prevented=await editor.evaluate((host, pngBytes)=>{
      const mac=/Mac/.test(navigator.platform);
      host.dispatchEvent(new KeyboardEvent("keydown",{key:"v",code:"KeyV",ctrlKey:!mac,metaKey:mac,bubbles:true,cancelable:true}));
      const transfer=new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(pngBytes)],"clipboard.png",{type:"image/png"}));
      const event=new ClipboardEvent("paste",{clipboardData:transfer,bubbles:true,cancelable:true});
      host.dispatchEvent(event);
      return event.defaultPrevented;
    },Array.from(bytes));
    assert(prevented,"Public Paste binding consumed the PNG MIME event");
    const pasted=async(present:boolean)=>page.waitForFunction(({selector,present})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Pasted Image")===present,{selector:composite,present},{timeout:90000});
    await pasted(true);
    const layers=JSON.parse((await surface.getAttribute("data-layers-json"))??"[]");
    const layer=layers.find((item:any)=>item.name==="Pasted Image");
    assert.deepEqual([layer.width,layer.height],[width,height],"Incoming PNG, rather than the retained crop, supplied the current layer");
    assert.deepEqual(layer.transform,{a:1,b:0,c:0,d:1,x:0,y:0},"External PNG has a centered root layer");
    assert.deepEqual((await png(page)).data,expected,"External PNG has the expected complete exported pixels");
    await action(page,"undo");await pasted(false);assert.deepEqual((await png(page)).data,hidden);
    await action(page,"redo");await pasted(true);assert.deepEqual((await png(page)).data,expected);
    assert.deepEqual(errors,[]);
    console.log("[STAGE] PNG clipboard MIME event superseded retained Copy and passed current-document Paste, exact pixels, Undo and Redo");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
