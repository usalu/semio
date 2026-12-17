  {
    assert.deepEqual([source.info.width,source.info.height],[32,32]);
    const editor=surface.getByRole("application",{name:"Image editor"});
    const layerList=async()=>JSON.parse((await surface.getAttribute("data-layers-json"))??"[]");
    const selectImported=async()=>{const item=await artifactLayer(page,"Imported Image");await item.row.getByRole("button",{name:"Imported Image",exact:true}).click();await item.row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout:30000});await item.panel.click();};
    const selectCrop=async()=>{await editor.focus();await page.keyboard.press("m");await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});for(let i=0;i<6;i++)await page.keyboard.press("Shift+ArrowRight");for(let i=0;i<4;i++)await page.keyboard.press("Shift+ArrowDown");await page.keyboard.press("Enter");await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:30000});};
    const menu=async(verb:string)=>{const label=verb[0].toUpperCase()+verb.slice(1);const command=page.getByRole("button",{name:"Command",exact:true}).filter({visible:true}).first();if(await command.isVisible()){if(await command.getAttribute("aria-pressed")!=="true")await command.click()}else await unfoldActionsRail(page);const row=page.getByText(label,{exact:true}).filter({visible:true}).first();if(!(await row.isVisible())){const group=page.getByText("Edit",{exact:true}).filter({visible:true}).first();await group.waitFor({timeout:10000});await group.click()}await row.waitFor({state:"visible",timeout:15000});await row.click();
      if(label==="Paste"){const execute=page.getByRole("button",{name:"Execute",exact:true}).filter({visible:true}).last();await pressActionRow(execute);}
      console.log("[CLIPBOARD MENU]",label);};
    const waitPasted=async(present:boolean)=>page.waitForFunction(({selector,present})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Pasted Image")===present,{selector:composite,present},{timeout:90000});
    const crop=Buffer.alloc(before.data.length),cut=Buffer.from(before.data),ox=16,oy=16;
    for(let y=oy;y<oy+5;y++)for(let x=ox;x<ox+7;x++){const dst=((top+y)*before.info.width+left+x)*4,src=(y*source.info.width+x)*4;source.data.copy(crop,dst,src,src+4);cut.fill(0,dst,dst+4)}
    await selectCrop();await menu("copy");
    await page.waitForFunction(()=>typeof (globalThis as any).__rasterSterileClipboard==="string"&&(globalThis as any).__rasterSterileClipboard.length>0,null,{timeout:90000}).catch(async error=>{
      console.log("[CLIPBOARD COPY FAILURE]",JSON.stringify(await page.evaluate(()=>({
        alerts:[...document.querySelectorAll('[role="alert"],[role="status"]')].map(e=>e.textContent?.trim()).filter(Boolean),
        tasks:[...document.querySelectorAll('[data-semio-task-manager-cancel]')].map(e=>({task:e.getAttribute("data-semio-task-manager-cancel"),body:e.parentElement?.parentElement?.textContent?.trim()})),
        selection:document.querySelector('[data-layers-json]')?.getAttribute("data-layers-json"),
      }))));
      throw error;
    });
    const written=await page.evaluate(()=>(globalThis as any).__rasterClipboardFragment);
    assert(Array.isArray(written?.packBytes),"Copy produces a rich Raster workspace fragment");
    const geometry=JSON.parse(written.dslText);
    assert.deepEqual([geometry.width,geometry.height,...geometry.origin],[7,5,ox,oy]);
    assert.deepEqual(geometry.transform,[1,0,0,1,-16,-16],"Clipboard transform maps source pixel origin to centered document coordinates");
    const writtenPng=await sharp(Buffer.from(written.packBytes)).raw().toBuffer({resolveWithObject:true});
    const expectedCrop=Buffer.alloc(7*5*4);
    for(let row=0;row<5;row++){const start=((oy+row)*source.info.width+ox)*4;source.data.copy(expectedCrop,row*7*4,start,start+7*4);}
    assert.deepEqual([writtenPng.info.width,writtenPng.info.height,writtenPng.info.channels],[7,5,4]);
    assert.deepEqual(writtenPng.data,expectedCrop,"Copy emits the exact selected source pixels");
    console.log("[STAGE] Copy published exact cropped clipboard PNG");
    assert.deepEqual((await png(page)).data,before.data,"Copy must preserve all pixels");
    const writesBeforeCut=await page.evaluate(()=>(globalThis as any).__rasterClipboardWrites.length);
    await menu("cut");
    await page.waitForFunction(count=>(globalThis as any).__rasterClipboardWrites.length>count,writesBeforeCut,{timeout:90000});
    await waitForImportedAsset(page,originalAsset,true);const cutAsset=await importedAsset(page);
    const cutFragment=await page.evaluate(()=>(globalThis as any).__rasterClipboardFragment);
    const cutGeometry=JSON.parse(cutFragment.dslText);
    assert.deepEqual(cutGeometry,geometry,"Cut uses the same still-active selection as Copy");
    const actualCut=(await png(page)).data;
    const differences=[];
    for(let i=0;i<actualCut.length;i+=4){if(!actualCut.subarray(i,i+4).equals(cut.subarray(i,i+4))){differences.push({x:i/4%before.info.width,y:Math.floor(i/4/before.info.width),actual:[...actualCut.subarray(i,i+4)],expected:[...cut.subarray(i,i+4)]});}}
    console.log("[CLIPBOARD CUT PIXELS]", JSON.stringify({geometry:cutGeometry,mismatched:differences.length,first:differences.slice(0,20)}));
    assert.equal(differences.length,0,"Cut must clear exactly the selected 7×5 pixels");
    await action(page,"undo");await waitForImportedAsset(page,originalAsset);assert.deepEqual((await png(page)).data,before.data,"Undo cut must restore original");
    await action(page,"redo");await waitForImportedAsset(page,cutAsset);assert.deepEqual((await png(page)).data,cut,"Redo cut must restore exact cleared pixels");
    await editor.focus();await page.keyboard.press("ControlOrMeta+v");await waitPasted(true);assert.deepEqual((await png(page)).data,before.data,"Keyboard Paste must restore the exact cut pixels");
    let pasted=(await layerList()).find((layer:any)=>layer.name==="Pasted Image");assert.deepEqual([pasted.width,pasted.height],[7,5],"Paste must contain selected envelope");
    assert.deepEqual(pasted.transform,{a:1,b:0,c:0,d:1,x:3.5,y:2.5},"Paste must offset its centered 7×5 layer frame");
    await selectImported();const inspection=page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first();await inspection.click();await page.getByLabel("Visible",{exact:true}).filter({visible:true}).first().click();
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.visible===false),composite,{timeout:30000});
    assert.deepEqual((await png(page)).data,crop,"Pasted crop must match every independent source pixel and transparency");
    await action(page,"undo");await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.visible===true),composite,{timeout:30000});
    await action(page,"undo");await waitPasted(false);assert.deepEqual((await png(page)).data,cut,"Undo cut-paste must reveal cut");
    await action(page,"redo");await waitPasted(true);assert.deepEqual((await png(page)).data,before.data,"Redo cut-paste must restore exact image");
    const archive=await downloadAction(page,EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);assert(decodeDocumentArchiveBytes(archive.bytes));
    const fresh=await(await browser.newContext(options)).newPage();fresh.on("pageerror",error=>errors.push(error.message));await recordBrowserDiagnostics(fresh);await boot(fresh);
    const [chooser]=await Promise.all([fresh.waitForEvent("filechooser"),action(fresh,IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)]);await chooser.setFiles({name:archive.name,mimeType:"application/octet-stream",buffer:archive.bytes});
    await fresh.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({timeout:90000,state:"attached"});
    await fresh.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Pasted Image"),composite,{timeout:90000});
    assert.deepEqual((await png(fresh)).data,before.data,"Fresh archive reopen must preserve cut-paste output");
    assert.deepEqual(errors,[]);console.log("[STAGE] Sterile clipboard Copy/Cut/Paste, exact crop/history/archive passed");await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
