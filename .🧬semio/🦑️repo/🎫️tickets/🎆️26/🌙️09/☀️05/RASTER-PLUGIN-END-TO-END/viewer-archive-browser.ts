import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const anchor='    await waitForCanvasColor(imagePanel.locator("[data-layers-json]").first(), [23, 120, 80]);\n    await edit.click();';
assert.equal(source.split(anchor).length,2,"Viewer workflow anchor changed");
source=source.replace(anchor,[
  '    await waitForCanvasColor(imagePanel.locator("[data-layers-json]").first(), [23, 120, 80]);',
  '    const archive=await downloadAction(page,EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);',
  '    assert.match(archive.name,/\\.semio-archive$/);',
  '    assert(decodeDocumentArchiveBytes(archive.bytes),"Viewer export must produce a valid editable document archive");',
  '    const fresh=await (await browser.newContext(options)).newPage();',
  '    fresh.on("pageerror",error=>errors.push(error.message));',
  '    await recordBrowserDiagnostics(fresh); await boot(fresh);',
  '    const [chooser]=await Promise.all([fresh.waitForEvent("filechooser"),action(fresh,IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)]);',
  '    await chooser.setFiles({name:archive.name,mimeType:"application/octet-stream",buffer:archive.bytes});',
  '    await fresh.locator(\'[data-notice-code="shell.documentTransfer.imported"]\').waitFor({state:"attached",timeout:90000});',
  '    await waitForImportedAsset(fresh,paintedAsset);',
  '    assert.deepEqual((await png(fresh)).data,edited.data,"Viewer archive reopened in Editor must preserve all edited RGBA");',
  '    assert.deepEqual(errors,[]);',
  '    console.log("[VIEWER ARCHIVE] original asset identity and exact edited RGBA reopened in a fresh Editor");',
  '    await fresh.context().close(); await browser.close(); await rm(downloadsPath,{recursive:true,force:true}); process.exit(0);',
  '    await edit.click();',
].join("\n"));
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[VIEWER ARCHIVE] syntax and anchor checked");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the normal React Raster URL");
process.env.RASTER_CHECK_VIEWER="1";
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"viewer-archive",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
