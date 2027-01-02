import assert from "node:assert/strict";
import {mkdir,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {createDriver,launchEditorPage} from "./bim-editor-driver.ts";
import {ifcWallBodyMountedV1} from "./bim-ifc-wall-body-mounted.ts";

/** 🌐 Runs the mounted wall body scenario in both supported languages. */
export async function ifcWallBodyBrowserV1(origin:string,output:string,component:string) {
  assert.match(component,/^[a-f0-9]{64}$/u);
  const results:Array<{language:"en"|"de";walls:number;selected:string}>=[];
  for(const language of ["en","de"] as const) {
    const folder=join(output,language);await mkdir(folder);
    const {browser,page,errors}=await launchEditorPage(language);
    try {const result=await ifcWallBodyMountedV1(createDriver(page,origin,folder,language));assert.deepEqual(errors,[]);results.push({language,...result});}
    finally {await browser.close();}
  }
  await writeFile(join(output,"ifc-wall-body-result.json"),JSON.stringify({component,results},null,2)+"\n",{flag:"wx"});
}
if(import.meta.main) {
  const {BIM_SMOKE_URL:origin,BIM_SMOKE_OUTPUT_DIR:output,BIM_SMOKE_COMPONENT_SHA256:component}=process.env;
  assert.ok(origin&&output&&component&&process.env.BIM_COMPACT_SITE==="1","Expected a prepared compact BIM candidate scenario");
  await ifcWallBodyBrowserV1(origin,output,component);
}
