const { createRequire } = require("node:module");
const { resolve } = require("node:path");
const assert = require("node:assert/strict");
const requireFixture = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const sharp = requireFixture("sharp");
(async () => {
 const png = await sharp({create:{width:1,height:1,channels:4,background:{r:0,g:0,b:255,alpha:1}}}).png().toBuffer();
 const svg = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" version="1.1" width="2" height="1" viewBox="0 0 2 1"><path d="M0 0h1v1H0z" fill="rgb(255,0,0)"/><image x="1" y="0" width="1" height="1" preserveAspectRatio="none" xlink:href="data:image/png;base64,${png.toString("base64")}"/></svg>`;
 const {data,info} = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 assert.deepEqual([info.width,info.height],[2,1]); assert.deepEqual([...data],[255,0,0,255,0,0,255,255]);
 console.log("Sharp rendered the vector and xlink raster pixels");
})().catch(error => { console.error(error); process.exitCode = 1; });
