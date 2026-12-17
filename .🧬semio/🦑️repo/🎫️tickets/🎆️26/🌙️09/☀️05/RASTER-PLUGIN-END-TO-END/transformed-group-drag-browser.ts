import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const anchor='  console.log("[STAGE] independent PNG pixel oracle passed");';
assert.equal(source.split(anchor).length,2,"Workflow anchor changed");
source=source.replace(anchor,anchor+`
  {
    assert.deepEqual([source.info.width,source.info.height],[32,32]);
    const command=page.getByRole("button",{name:"Command",exact:true});
    if(await command.getAttribute("aria-pressed")!=="true") await command.click();
    await page.getByRole("tab",{name:"Document",exact:true}).click();
    await page.getByRole("button",{name:"Add Layer…",exact:true}).click();
    const kind=page.getByRole("combobox",{name:"Layer Kind",exact:true});
    if(await kind.evaluate(node=>node.tagName==="SELECT")) await kind.selectOption("group");
    else {await kind.click();await page.getByRole("option",{name:"Group",exact:true}).click();}
    await page.getByRole("button",{name:/^Add Layer Execute/}).getByRole("button",{name:"Execute",exact:true}).click();
    const group=await artifactLayer(page,"Group");await group.row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout:30000});
    await group.panel.click();
    const state=()=>surface.evaluate(element=>JSON.parse(element.getAttribute("data-layers-json")??"[]") as Array<{id:string;name:string;imageKey?:string;transform?:{x?:number};children?:Array<{id:string;name:string;imageKey?:string}>}>);
    const start=await state(), groupEntry=start.find(item=>item.name==="Group"), childEntry=start.find(item=>item.name==="Imported Image");
    assert(groupEntry&&childEntry?.imageKey===originalAsset,"Expected distinct root group and original layer");
    const groupX=groupEntry.transform?.x??0;
    await page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
    const x=page.locator('input[id$=".transformX.input"]:visible').first();await x.fill(String(groupX+13));await x.press("Tab");
    await page.waitForFunction(({selector,id,value})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:{id:string;transform?:{x?:number}})=>layer.id===id&&Math.abs((layer.transform?.x??0)-value)<1e-8),{selector:composite,id:groupEntry.id,value:groupX+13},{timeout:90000});
    await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    assert.deepEqual((await png(page)).data,before.data,"Moving an empty group must preserve all pixels");
    const groupTree=await artifactLayer(page,"Group"), imported=await artifactLayer(page,"Imported Image");
    const sourceLevel=await imported.row.getAttribute("aria-level"),groupLevel=await groupTree.row.getAttribute("aria-level");
    assert(sourceLevel&&groupLevel);assert.equal(sourceLevel,groupLevel);
    if(await groupTree.row.getAttribute("aria-expanded")==="false")await groupTree.row.getByRole("button",{name:/^Group(?: Group)?$/}).click();
    await imported.row.hover();
    const dragHandle=imported.row.locator('[data-slot="drag-handle"]').first();
    await dragHandle.waitFor({state:"visible",timeout:15000});
    const sourceBox=await dragHandle.boundingBox(), targetBox=await groupTree.row.boundingBox();
    assert(sourceBox&&targetBox&&targetBox.height>4,"Visible drag handle and group target required");
    await dragHandle.dragTo(groupTree.row,{targetPosition:{x:targetBox.width/2,y:targetBox.height/2}});
    const nested=imported.row.and(page.locator('[aria-level="'+(Number(groupLevel)+1)+'"]'));
    await nested.waitFor({timeout:30000});
    const hierarchy=async(nestedExpected:boolean)=>page.waitForFunction(({selector,gid,cid,key,nestedExpected})=>{
      const roots=JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]"), group=roots.find((v:{id:string})=>v.id===gid);
      const child=(nestedExpected?group?.children:roots)?.find((v:{id:string})=>v.id===cid);
      return child?.imageKey===key&&(nestedExpected?!roots.some((v:{id:string})=>v.id===cid):!group?.children?.some((v:{id:string})=>v.id===cid));
    },{selector:composite,gid:groupEntry.id,cid:childEntry.id,key:originalAsset,nestedExpected},{timeout:30000});
    await hierarchy(true);await groupTree.panel.click();
    const translated=Buffer.alloc(before.data.length);
    for(let y=0;y<source.info.height;y++)source.data.copy(translated,((top+y)*before.info.width+left+13)*4,y*source.info.width*4,(y+1)*source.info.width*4);
    assert.deepEqual((await png(page)).data,translated,"Reparenting under the translated group must shift the source exactly 13 pixels");
    await action(page,"undo");await hierarchy(false);
    assert.deepEqual((await png(page)).data,before.data,"Undo reparent must restore the exact root layer image");
    await action(page,"redo");await hierarchy(true);
    assert.deepEqual((await png(page)).data,translated,"Redo reparent must restore the exact grouped image");
    console.log("[TRANSFORMED GROUP DRAG] parent identity, image asset, exact pixels and Undo/Redo passed");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[TRANSFORMED GROUP DRAG] workflow anchor and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"transformed-group-drag",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
