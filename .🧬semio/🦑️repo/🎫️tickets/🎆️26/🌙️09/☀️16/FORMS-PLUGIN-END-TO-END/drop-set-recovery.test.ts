import { expect, test } from "bun:test";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import { importDroppedFilesV1, takesDroppedSetV1, DROPPED_FILE_ARG, droppedSetNoticeTextV1, droppedFileImportEffectV1, fileDropPortV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import { takePastedMediaV1, preselectedFilesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import type { AppDefinition } from "@semio-tech/framework";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const command={id:"importModel",args:[{id:"fileDrop",schema:{options:fixture.accept.map(value=>({value}))}},{id:"fileDropBytes",schema:{max:fixture.maximumSetBytes}},{id:fixture.setArg,schema:{max:fixture.maximumSetBytes}},{id:fixture.documentsArg,schema:{options:fixture.documents.map(value=>({value}))}}]};
const app={controllerId:"studio",commands:[command]} as unknown as AppDefinition;
test("authored dropped-file sets retain every file and enforce limits", async()=>{
 expect(takesDroppedSetV1(app)).toBe(true);
 const {lookup} = createRequire(import.meta.url)("mime-types") as {lookup: (name:string)=>string|false};
 expect(lookup("model.gltf")).toBe("model/gltf+json");
 expect(lookup("model.glb")).toBe("model/gltf-binary");
 for(const row of fixture.drops){
  const log:unknown[]=[];
  await importDroppedFilesV1(app,"scene",row.files.map(file=>new File([new Uint8Array(file.bytes)],file.name)),{open:async file=>void log.push({open:file.name}),dispatch:async ({args})=>void log.push({import:takePastedMediaV1(args[DROPPED_FILE_ARG])!.map(file=>file.name)}),refuse:(_name,maximumBytes)=>void log.push({refuse:maximumBytes}),report:report=>void log.push({report})});
  expect(log,row.name).toEqual(row.log);
 }
 const files=[new File(["a"],"one.gltf"),new File(["b"],"one.bin")],port=fileDropPortV1(app,files[0]!)!;
 expect(preselectedFilesV1(droppedFileImportEffectV1(port,files) as object)).toEqual(files);
 expect(preselectedFilesV1(droppedFileImportEffectV1(port,[files[0]!]) as object)).toEqual([files[0]!]);
 for(const row of fixture.notices){expect(droppedSetNoticeTextV1(row.report,"en-GB")).toBe(row.en??undefined);expect(droppedSetNoticeTextV1(row.report,"de-CH")).toBe(row.de??undefined);}
});
test("input funnel retains the complete dropped set through the import effect",()=>{
 const source=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts","utf8");
 expect(source).not.toContain("const [dropped] = takePastedMediaV1");
 expect(source).toContain("droppedFileImportEffectV1(port, dropped)");
});
