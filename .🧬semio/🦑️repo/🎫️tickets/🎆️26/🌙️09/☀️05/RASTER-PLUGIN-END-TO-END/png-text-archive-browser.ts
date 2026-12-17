import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";
import { png as textPng } from "./png-text-reference.ts";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const image='  const image = await sharp(pixels, { raw: { width, height: width, channels: 4 } }).png({ compressionLevel: diagnostic ? 9 : 0 }).toBuffer();';
assert.equal(source.split(image).length,2,"PNG import generator anchor changed");
source=source.replace(image,'  const image = Buffer.from('+JSON.stringify([...textPng])+');');
const anchor='  console.log("[STAGE] independent PNG pixel oracle passed");';
assert.equal(source.split(anchor).length,2,"Workflow anchor changed");
source=source.replace(anchor,anchor+`
  {
    const archive=await downloadAction(page,EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
    const decoded=decodeDocumentArchiveBytes(archive.bytes);assert(decoded.parent_pack.length>0&&decoded.parent_spr.length>0);
    console.log("[PNG TEXT ARCHIVE]",JSON.stringify({parentPackBytes:decoded.parent_pack.length,parentSprBytes:decoded.parent_spr.length,members:decoded.members.length,metadataVerified:false}));
    for(const [path,bytes] of [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/png-text-proof.semio-archive",".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/png-text-parent.spk",".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/png-text-parent.spr"] .map((path,index)=>[path,[archive.bytes,decoded.parent_pack,decoded.parent_spr][index]] as const))await writeFile(path,bytes!,{flag:"wx"});
    console.log("[PNG TEXT IMPORTED ASSET]",originalAsset);
    const fresh=await (await browser.newContext(options)).newPage();fresh.on("pageerror",error=>errors.push(error.message));await recordBrowserDiagnostics(fresh);await boot(fresh);
    const [chooser]=await Promise.all([fresh.waitForEvent("filechooser"),action(fresh,IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)]);
    await chooser.setFiles({name:archive.name,mimeType:"application/octet-stream",buffer:archive.bytes});
    await fresh.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({state:"attached",timeout:90000});await waitForImportedAsset(fresh,originalAsset);
    assert.deepEqual((await png(fresh)).data,before.data,"Reopened archive must preserve every independently decoded PNG pixel");
    console.log("[PNG TEXT ARCHIVE] pixel round trip passed; metadata is NOT verified");
    await fresh.context().close();await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[PNG TEXT ARCHIVE] workflow anchors and syntax verified; metadata decode unavailable");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"png-text-archive",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
