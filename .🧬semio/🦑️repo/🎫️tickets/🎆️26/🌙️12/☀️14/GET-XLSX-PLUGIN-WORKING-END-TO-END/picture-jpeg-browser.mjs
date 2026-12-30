import "./xlsx-window-model-harness.ts";
const { chromium, webkit } = await import("playwright");
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const base = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures';
const spec = JSON.parse(readFileSync(`${base}/picture-jpeg.json`, 'utf8'));
const source = `data:image/jpeg;base64,${readFileSync(`${base}/picture-jpeg.jpg`).toString('base64')}`;
const browser = await (process.env.XLSX_BROWSER_ENGINE === "webkit" ? webkit : chromium).launch();
try {
 const page = await browser.newPage();
 const value = await page.evaluate(async src => {
  const image = new Image();image.src = src;await image.decode();
  const canvas = document.createElement('canvas');canvas.width=image.naturalWidth;canvas.height=image.naturalHeight;
  const context=canvas.getContext('2d');context.drawImage(image,0,0);
  return {width:image.naturalWidth,height:image.naturalHeight,pixel:[...context.getImageData(0,0,1,1).data]};
 },source);
 assert.equal(value.width,spec.width);assert.equal(value.height,spec.height);assert(value.pixel.slice(0,3).every((v,i)=>Math.abs(v-spec.color[i])<=3));assert.equal(value.pixel[3],255);
 console.log('The managed browser decoded admitted JPEG dimensions and pixel');
} finally { await browser.close(); }
