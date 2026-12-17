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
    type GroupNode={id:string;name:string;imageKey?:string;transform?:{x?:number;y?:number};children?:GroupNode[]};
    const roots=():Promise<GroupNode[]>=>surface.evaluate(element=>JSON.parse(element.getAttribute("data-layers-json")??"[]"));
    const find=(nodes:GroupNode[],id:string):GroupNode|undefined=>{for(const n of nodes){if(n.id===id)return n;const v=find(n.children??[],id);if(v)return v;}return undefined;};
    const row=(id:string)=>page.getByRole("treeitem").and(page.locator('[id='+JSON.stringify('panel:framework.panel.artifact/'+id)+']'));
    const artifact=page.getByRole("tab",{name:"Artifact",exact:true}).or(page.getByRole("button",{name:"Artifact",exact:true})).filter({visible:true}).first();
    const originalRoots=await roots(), image=originalRoots.find(n=>n.name==="Imported Image");assert(image?.imageKey===originalAsset);
    const createGroup=async()=>{
      const beforeIds=(await roots()).map(n=>n.id), command=page.getByRole("button",{name:"Command",exact:true});
      if(await command.getAttribute("aria-pressed")!=="true") await command.click();
      const documentTab=page.getByRole("tab",{name:"Document",exact:true});
      const add=page.getByRole("button",{name:"Add Layer…",exact:true}).filter({visible:true}).first();
      const execute=page.getByRole("button",{name:/^Add Layer Execute/}).getByRole("button",{name:"Execute",exact:true});
      for(let attempt=0;attempt<2&&!(await add.isVisible())&&!(await execute.isVisible());attempt++)await documentTab.click();
      if(!(await execute.isVisible())){await add.waitFor({state:"visible",timeout:15000});await add.click();}
      const kind=page.getByRole("combobox",{name:"Layer Kind",exact:true});
      if(await kind.evaluate(node=>node.tagName==="SELECT")) await kind.selectOption("group");else {await kind.click();await page.getByRole("option",{name:"Group",exact:true}).click();}
      await execute.click();
      await page.waitForFunction(({selector,beforeIds})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((n:GroupNode)=>n.name==="Group"&&!beforeIds.includes(n.id)),{selector:composite,beforeIds},{timeout:30000});
      const added=(await roots()).find(n=>n.name==="Group"&&!beforeIds.includes(n.id));assert(added);console.log("[NESTED GROUPS] created root group",added.id);return added;
    };
    const outer=await createGroup(), inner=await createGroup();assert.notEqual(outer.id,inner.id);
    const assertSeparateRoots=async()=>{const current=await roots(),a=current.find(n=>n.id===outer.id),b=current.find(n=>n.id===inner.id);assert(a&&b,"Both groups must remain roots before the explicit move");assert.equal(a.children?.length??0,0,"The outer group must start empty");assert.equal(b.children?.length??0,0,"The inner group must start empty");};
    await assertSeparateRoots();
    const select=async(id:string)=>{if(!(await row(id).isVisible()))await artifact.click();await row(id).locator('button[data-slot="tree-label"]').first().press("Enter");await row(id).and(page.getByRole("treeitem",{selected:true})).waitFor({timeout:30000});};
    const setPosition=async(node:GroupNode,axis:"x"|"y",delta:number)=>{
      await select(node.id);await assertSeparateRoots();await artifact.click();
      await page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
      const input=page.locator('input[id$=".transform'+axis.toUpperCase()+'.input"]:visible').first(),value=(node.transform?.[axis]??0)+delta;
      await input.fill(String(value));await input.press("Tab");
      await page.waitForFunction(({selector,id,axis,value})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((n:GroupNode)=>n.id===id&&Math.abs((n.transform?.[axis]??0)-value)<1e-8),{selector:composite,id:node.id,axis,value},{timeout:90000});
      await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    };
    await setPosition(outer,"x",13);await setPosition(inner,"y",-7);await assertSeparateRoots();
    assert.deepEqual((await png(page)).data,before.data,"Moving empty groups must preserve all pixels");
    const place=async(sourceId:string,targetId:string)=>{
      await select(sourceId);const targetRow=row(targetId);await targetRow.waitFor({timeout:30000});
      if(await targetRow.getAttribute("aria-expanded")==="false")await targetRow.getByRole("button",{name:/^Group(?: Group)?$/}).click();
      await targetRow.getByRole("button",{name:/move selected layer into group/i}).press("Enter");
    };
    const path=async(nestedGroups:boolean,nestedImage:boolean)=>page.waitForFunction(({selector,outerId,innerId,imageId,key,nestedGroups,nestedImage})=>{
      const rs=JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]"),outer=rs.find((n:GroupNode)=>n.id===outerId);
      const inner=(nestedGroups?outer?.children:rs)?.find((n:GroupNode)=>n.id===innerId);
      const image=(nestedImage?inner?.children:rs)?.find((n:GroupNode)=>n.id===imageId);
      return Boolean(inner&&image?.imageKey===key&&(nestedGroups?!rs.some((n:GroupNode)=>n.id===innerId):!outer?.children?.some((n:GroupNode)=>n.id===innerId))&&(nestedImage?!rs.some((n:GroupNode)=>n.id===imageId):!inner?.children?.some((n:GroupNode)=>n.id===imageId)));
    },{selector:composite,outerId:outer.id,innerId:inner.id,imageId:image.id,key:originalAsset,nestedGroups,nestedImage},{timeout:30000});
    await place(inner.id,outer.id);await path(true,false);
    await place(image.id,inner.id);await path(true,true);await artifact.click();
    const translated=Buffer.alloc(before.data.length);
    for(let y=0;y<source.info.height;y++)source.data.copy(translated,((top-7+y)*before.info.width+left+13)*4,y*source.info.width*4,(y+1)*source.info.width*4);
    assert.deepEqual((await png(page)).data,translated,"Two ancestor translations must compose exactly across the full image");
    const current=await roots();assert.equal(find(current,image.id)?.imageKey,originalAsset);
    await action(page,"undo");await path(true,false);assert.deepEqual((await png(page)).data,before.data,"Undo image nesting must restore exact root pixels");
    await action(page,"undo");await path(false,false);assert.deepEqual((await png(page)).data,before.data,"Undo group nesting must preserve root pixels");
    await action(page,"redo");await path(true,false);assert.deepEqual((await png(page)).data,before.data,"Redo group nesting leaves root pixels unchanged");
    await action(page,"redo");await path(true,true);assert.deepEqual((await png(page)).data,translated,"Redo image nesting restores exact composed pixels");
    console.log("[NESTED GROUPS] two parent identities, composed translations and exact Undo/Redo passed");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[NESTED GROUPS] workflow anchor and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"nested-groups-composed-translation",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
