/** 🔁 Reopens real wall drafts after a release update and total origin loss. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import specification from "./IFC4-RAIL-DEPTH-CASE.json";

const file=resolve(import.meta.dirname,"ifc-real-release-draft-handoff.ts");
let source=readFileSync(file,"utf8");
const once=(text:string,before:string,after:string) => {
  assert.equal(text.split(before).length,2,before);
  return text.replace(before,() => after);
};
source=once(source,
  'const fixture=oldDepth?metreFixture:materialFixture;',
  'const fixture=resolve(wallCases.fixture);');
const oldValue="const changed=oldDepth?";
const startOld=source.indexOf(oldValue),endOld=source.indexOf("\nassert.notEqual(changed,original);",startOld);
assert.ok(startOld>0&&endOld>startOld);
source=source.slice(0,startOld)+`const baseWall="#270541= IFCEXTRUDEDAREASOLID(#270539,#270540,#19,450.);";
const changed=original.replace(baseWall,baseWall.replace("450.","600.5"));`+source.slice(endOld);
const editStart=source.indexOf("  if(oldDepth){"),editEnd=source.indexOf('  await editor.locator("#undo:enabled").waitFor();',editStart);
assert.ok(editStart>0&&editEnd>editStart);
source=source.slice(0,editStart)+`
  await editWallDepth(editor,270549,"450. mm","600.5","mm");
`+source.slice(editEnd);
const rail=`
async function editWallDepth(page,id,previous,value,unit) {
  await page.locator("#entity-search:enabled").fill("#"+id);
  await page.locator('#entity option[value="'+id+'"]').waitFor({state:"attached"});
  await page.locator("#entity").selectOption(String(id));
  const body=page.locator("#selected-preview");
  if (await body.isVisible()) await body.click();
  await page.getByRole("button",{name:"Read depth"}).click();
  await page.waitForFunction(text=>document.querySelector("#ifc-column-depth-inspection")?.textContent===text,"Extrusion depth: "+previous);
  await page.getByLabel("Extrusion depth ("+unit+")").fill(value);
  await page.getByRole("button",{name:"Apply depth"}).click();
  await page.locator("#undo:enabled").waitFor();
}
async function railFrame(page) {
  const selector=page.locator("#entity");
  if (await selector.inputValue()!=="219") {
    await page.locator("#entity-search:enabled").fill("#219");
    await page.locator('#entity option[value="219"]').waitFor({state:"attached"});
    await selector.selectOption("219");
  }
  await page.locator("#fit:enabled").click();
  await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
  return page.locator("#view").screenshot();
}
async function verifyRailOffline(page) {
  const name="rail-wall-offline.ifc";
  const original=await readFile(${JSON.stringify(resolve(specification.fixture))},"utf8");
  const source=original.split("\\n");
  for (const edit of ${JSON.stringify(specification.changes)}) {
    const prefix="#"+edit.id+"="+edit.type+"(";
    const index=source.findIndex(row=>row.startsWith(prefix)),line=source[index];
    assert.ok(index>=0);
    const end=line.lastIndexOf(");"),args=line.slice(prefix.length,end).split(",");
    assert.equal(args[edit.argumentIndex],edit.before);
    args[edit.argumentIndex]=edit.after;
    source[index]=prefix+args.join(",")+line.slice(end);
  }
  const edited=source.join("\\n");
  await page.locator("#file").setInputFiles({name,mimeType:"application/x-ifc",buffer:Buffer.from(original)});
  await editWallDepth(page,219,"2.8 m","3.5","m");
  assert.equal(await download(page),edited);
  const revised=await railFrame(page);
  await page.locator("#draft-save").click();
  await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
  assert.equal((await page.reload())?.status(),200);
  assert.deepEqual(await mounted(page),fingerprint(next));
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#draft-resume").click();
  const doc=page.locator("#draft-documents option").filter({hasText:name});
  await doc.first().waitFor({state:"attached"});
  assert.equal(await doc.count(),1);
  await page.locator("#draft-documents").selectOption(await doc.first().getAttribute("value")??"");
  await page.locator("#draft-revisions option").first().waitFor({state:"attached"});
  await page.locator("#draft-revisions").selectOption({index:0});
  await page.locator("#draft-open").click();
  await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent?.startsWith("Local draft restored"));
  assert.equal(await download(page),edited);
  const restored=await railFrame(page);
  await page.getByRole("button",{name:"Read depth"}).click();
  await page.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent==="Extrusion depth: 3.5 m");
  const digest=async data=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",data)),n=>n.toString(16).padStart(2,"0")).join("");
  assert.equal(await digest(restored),await digest(revised),"Selected IFC4 wall fitted raster changed after offline draft restore");

  await page.locator("#undo").click();
  await page.locator("#redo:enabled").waitFor();
  assert.equal(await download(page),original);
  await page.locator("#redo").click();
  await page.locator("#redo:disabled").waitFor();
  assert.equal(await download(page),edited);
}
`;
source=once(source,"const browser=await chromium.launch();",rail+"\nconst browser=await chromium.launch();");
const nextStart=source.indexOf("  const wallVerified="),nextEnd=source.indexOf("  console.log(JSON.stringify({oldPin",nextStart);
assert.ok(nextStart>0&&nextEnd>nextStart);
source=source.slice(0,nextStart)+`
  const rail=await context.newPage();
  rail.setDefaultTimeout(7500);
  assert.equal((await rail.goto(host.url.href))?.status(),200);
  assert.deepEqual(await mounted(rail),fingerprint(next));
  await rail.locator("#editor").waitFor({state:"visible"});
  await verifyRailOffline(rail);
  const wallVerified=true,railVerified=true;
`+source.slice(nextEnd);
source=once(source,"oldDepth,depthVerified,wallVerified","oldWall:true,railVerified,wallVerified");
plugin({name:"rail-release-handoff",setup(builder) {
  builder.onLoad({filter:/ifc-real-release-draft-handoff[.]ts$/u},() => ({contents:source,loader:"ts",resolveDir:dirname(file)}));
}});
await import(pathToFileURL(file).href);
