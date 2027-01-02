import assert from "node:assert/strict";
import {mkdir,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {chooseBim,openFile,openWith} from "./bim-acceptance-gaps.ts";
import {createDriver,launchEditorPage} from "./bim-editor-driver.ts";
import {readMountedIfcModelV1} from "./bim-mounted-ifc-model.ts";
import {verifyIfcLturnModelV1} from "./bim-ifc-lturn-model.ts";
import spec from "./bim-ifc-lturn-spec.ts";
import {readIfcLturnFixtureV1} from "./bim-ifc-lturn-fixtures.ts";
/** 🌐 Opens each sealed unit fixture in both editor languages. */
export async function ifcLturnBrowserV1(origin:string,output:string,component:string,sourceRoot:string){
 assert.match(component,/^[a-f0-9]{64}$/u);
 const results:Array<{language:"en"|"de";unit:string;stairs:number;id:string}>=[];
 for(const language of ["en","de"] as const)for(const fixture of spec.fixtures){
  const source=await readIfcLturnFixtureV1(sourceRoot,fixture);
  const folder=join(output,language+"-"+fixture.unit);await mkdir(folder);
  const {browser,page,errors}=await launchEditorPage(language);
  try{
   const driver=createDriver(page,origin,folder,language);
   const model=await readMountedIfcModelV1(driver,fixture.file,source);
   verifyIfcLturnModelV1(model);
   const saved=fixture.file.replace(/\.ifc$/i,"-native.json");
   await driver.boot();
   const opened=page.locator('[data-notice-code="shell.documentTransfer.file-opened"], [data-notice-code="shell.documentTransfer.file-opened-converted"]').filter({hasText:saved}).first();
   await openFile(driver,join(folder,saved));
   const dialog=openWith(driver);
   if(await dialog.waitFor({state:"visible",timeout:8000}).then(()=>true,()=>false)){await chooseBim(driver,dialog);await dialog.waitFor({state:"hidden",timeout:30000});}
   await opened.waitFor({state:"visible",timeout:120000});
   await driver.show("plan");
   const reopened=JSON.parse((await driver.download("reopened.json",()=>driver.action("plan","exportModel",{format:"json"}))).toString("utf8"));
   results.push({language,unit:fixture.unit,...verifyIfcLturnModelV1(reopened)});
   assert.deepEqual(errors,[]);
  }finally{await browser.close();}
 }
 await writeFile(join(output,"ifc-lturn-result.json"),JSON.stringify({component,results},null,2)+"\n",{flag:"wx"});
}
if(import.meta.main){
 const {BIM_SMOKE_URL:origin,BIM_SMOKE_OUTPUT_DIR:output,BIM_SMOKE_COMPONENT_SHA256:component,BIM_SOURCE_ROOT:sourceRoot}=process.env;
 assert.ok(origin&&output&&component&&sourceRoot&&process.env.BIM_COMPACT_SITE==="1","Expected sealed BIM candidate and immutable source");
 await ifcLturnBrowserV1(origin,output,component,sourceRoot);
}
