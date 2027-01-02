import assert from "node:assert/strict";
import {mkdir,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {createDriver,launchEditorPage} from "./bim-editor-driver.ts";
import {ifcColumnPlacementMountedV1} from "./bim-ifc-column-placement-mounted.ts";

const languages=["en","de"] as const;
/** 🌐 Runs the guarded IFC import scenario in two fresh browser sessions. */
export async function ifcColumnPlacementBrowserV1(origin:string,output:string,component:string) {
  assert.match(component,/^[a-f0-9]{64}$/u);
  const results:Array<{language:typeof languages[number];columns:number;skipped:number}>=[];
  for(const language of languages) {
    const folder=join(output,language);await mkdir(folder);
    const {browser,page,errors}=await launchEditorPage(language);
    try {
      const result=await ifcColumnPlacementMountedV1(createDriver(page,origin,folder,language));
      assert.deepEqual(errors,[],"IFC column placement browser reported page errors");
      results.push({language,...result});
    } finally { await browser.close(); }
  }
  await writeFile(join(output,"ifc-column-placement-result.json"),JSON.stringify({component,results},null,2)+"\n",{flag:"wx"});
}
if(import.meta.main) {
  const {BIM_SMOKE_URL:origin,BIM_SMOKE_OUTPUT_DIR:output,BIM_SMOKE_COMPONENT_SHA256:component}=process.env;
  assert.ok(origin&&output&&component&&process.env.BIM_COMPACT_SITE==="1","Expected a prepared compact BIM candidate scenario");
  await ifcColumnPlacementBrowserV1(origin,output,component);
}
