import { chromium } from 'playwright';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { readFile } from 'node:fs/promises';
import { performance } from 'node:perf_hooks';
const [site, fixture] = process.argv.slice(2);
if (!site || !fixture) throw Error('expected package and fixture');
const { serveStaticSite, closeStaticSite } = await import(pathToFileURL(resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts')).href);
const {server, origin} = await serveStaticSite(resolve(site));
const browser = await chromium.launch();
try {
  for (const optimized of [false,true]) {
  const page = await browser.newPage({viewport:{width:1280,height:900}});
  if (optimized) {
    const source = await readFile(resolve(site,'app.js'),'utf8');
    const old = 'let l,c=!1,f=0;for(let{points:s,paint:E,target:m,texture:p,cornerOffset:T,uv:y}of n){let[u,I,R]=s;if(l!==E)e.fillStyle=E.fill,e.globalAlpha=E.opacity,l=E;';
    const replacement = 'let l,c=!1,f=0,q;for(let{points:s,paint:E,target:m,texture:p,cornerOffset:T,uv:y}of n){let[u,I,R]=s;if(l!==E)e.fillStyle=E.fill,q!==E.opacity&&(e.globalAlpha=E.opacity,q=E.opacity),l=E;';
    if (source.split(old).length !== 2) throw Error('compiled renderer anchor changed');
    await page.route('**/app.js*', route => route.fulfill({status:200,contentType:'text/javascript',body:source.replace(old,replacement)}));
  }
  await page.addInitScript((instrument) => {
    const counts: Record<string, {sets:number; same:number}> = {};
    Object.assign(window, {__styleCounts:counts});
    if (!instrument) return;
    for (const name of ['fillStyle','strokeStyle','globalAlpha','lineWidth']) {
      const prototype = CanvasRenderingContext2D.prototype;
      const descriptor = Object.getOwnPropertyDescriptor(prototype, name)!;
      const stats = counts[name] = {sets:0,same:0};
      Object.defineProperty(prototype, name, {...descriptor, set(value) {
        stats.sets++;
        if (descriptor.get!.call(this) === value) stats.same++;
        descriptor.set!.call(this, value);
      }});
    }
  }, process.env.IFC_STYLE_INSTRUMENT === '1');
  await page.goto(origin);
  await page.locator('#language').selectOption('en');
  await page.locator('#editor').waitFor({state:'visible'});
  await page.locator('#file').setInputFiles(resolve(fixture));
  await page.waitForFunction(() => /^(Ready|Could not complete)/.test(document.querySelector('#status')?.textContent ?? ''), undefined, {timeout:120000});
  await page.waitForFunction(() => !(document.querySelector('#download-preview') as HTMLButtonElement).disabled, undefined, {timeout:120000});
  for (const name of ['default','edges-off','snap-on']) {
    if (name === 'edges-off') await page.locator('#surface-edges').click();
    if (name === 'snap-on') { await page.locator('#measure').click(); await page.locator('#measure-snap').click(); }
    await page.evaluate(() => {for (const value of Object.values((window as any).__styleCounts) as any[]) {value.sets=0;value.same=0;}});
    const elapsed:number[]=[];
    for(let i=0;i<8;i++) {
      const started=performance.now();
      await page.locator('#right').click();
      await page.evaluate(() => new Promise<void>(r => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
      await page.waitForFunction(() => !(document.querySelector('#download-preview') as HTMLButtonElement).disabled, undefined, {timeout:120000});
      elapsed.push(performance.now()-started);
    }
    const result = await page.evaluate(async () => {const canvas=document.querySelector<HTMLCanvasElement>('#view')!;const data=canvas.getContext('2d')!.getImageData(0,0,canvas.width,canvas.height).data;const digest=await crypto.subtle.digest('SHA-256',data);return {counts:(window as any).__styleCounts, rgbaSha256:Array.from(new Uint8Array(digest),n=>n.toString(16).padStart(2,'0')).join('')};});
    console.log(JSON.stringify({optimized,name,elapsed,...result}));
  }
  await page.close();
  }
} finally { await browser.close(); await closeStaticSite(server); }
