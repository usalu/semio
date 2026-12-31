import {chromium} from "playwright";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {resolve} from "node:path";
import assert from "node:assert/strict";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/",bmp="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️canonical-byte-authority/",load=(p:string)=>import(pathToFileURL(resolve(p)).href);
const {createWgpuPageHostIo}=await load(base+"🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts"),{createWgpuPickedFiles}=await load(base+"🎯️targets/🧊️wgpu/🛬️picked-files/🟦️.ts"),expected=JSON.parse(await readFile(bmp+"rgba8-direct-rgb24.json","utf8"));
const bytes=await readFile(bmp+"rgba8-opaque-direct-rgb24.bmp"),files=createWgpuPickedFiles(),held=files.hold(new File([bytes],"opaque.bmp",{type:"image/x-ms-bmp"}));
const [{contents}]=JSON.parse(await createWgpuPageHostIo(files)(JSON.stringify({op:"import-held-file",token:held.token,readAs:"dataUrl",maxFileBytes:16777216,accept:"image/bmp,image/tiff"}),null));assert.ok(contents.startsWith("data:image/bmp;base64,"));
const browser=await chromium.launch({headless:true});try{const page=await browser.newPage();const decoded=await page.evaluate(async (data:string)=>{const response=await fetch(data),image=await createImageBitmap(await response.blob()),canvas=document.createElement("canvas");canvas.width=image.width;canvas.height=image.height;const ctx=canvas.getContext("2d")!;ctx.drawImage(image,0,0);const rgba=Array.from(ctx.getImageData(0,0,image.width,image.height).data);image.close();return {width:canvas.width,height:canvas.height,rgba};},contents);assert.deepEqual(decoded,{width:expected.width,height:expected.height,rgba:[...expected.rgb,255]});console.log("BMP browser decode and real host data URL match neutral pixels");}finally{await browser.close();}
