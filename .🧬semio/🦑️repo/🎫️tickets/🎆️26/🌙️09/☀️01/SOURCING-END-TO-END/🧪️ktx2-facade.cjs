const { chromium } = require('playwright');
const fs = require('node:fs');
const path = require('node:path');
(async () => {
  const { createServer } = await import('vite');
  const fixture = Buffer.from(await (await fetch('https://media.githubusercontent.com/media/KhronosGroup/KTX-Software/186a0b4a3a02f4c3606344f83c4e246033799a63/tests/resources/ktx2/alpha_simple_blze.ktx2')).arrayBuffer());
  if (fixture.length !== 375 || require('node:crypto').createHash('sha256').update(fixture).digest('hex') !== '59042e0998161c8dd3d5dc66b9f879fe30b7111aaa6214d910960c870d3dcb5b') throw Error('fixture mismatch');
  const adapter = path.resolve('🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🗿️framework-exports/gltf-preview.ts');
  const plugin = { name:'actual-ktx2-adapter', resolveId(id) { return id === 'virtual:adapter' ? adapter : null; }, transformIndexHtml(html, context) { if (!context.path.endsWith('ktx2-decode.html')) return html; return html.replace("import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';", "import { gltfPreviewLoaderFor } from 'virtual:adapter';").replace("const ktx = new KTX2Loader(manager).setTranscoderPath('decoder/').detectSupport(renderer);", "const Loader = gltfPreviewLoaderFor(renderer); if (Loader !== gltfPreviewLoaderFor(renderer)) throw Error('unstable loader');").replace('await new GLTFLoader().setKTX2Loader(ktx).parseAsync(glb, "./")', 'await new Loader().loadAsync(URL.createObjectURL(new Blob([glb], {type:"model/gltf-binary"})))').replace('ktx.dispose(); renderer.dispose();', 'renderer.dispose();'); } };
  const transform = plugin.transformIndexHtml;
  plugin.configureServer = (server) => { server.middlewares.use('/fixture.ktx2', (_req, res) => { res.setHeader('content-type', 'image/ktx2'); res.end(fixture); }); };
  plugin.transformIndexHtml = { order:'pre', handler: (html, context) => { const result = transform(html, context); return context.path.endsWith('ktx2-decode.html') ? result.replace('window.proof =', 'let created=0, terminated=0; const NativeWorker=window.Worker; window.Worker=class extends NativeWorker { constructor(...args){super(...args);created++;} terminate(){terminated++;return super.terminate();} }; window.proof =').replace('return {ok:true', 'return {created,terminated,ok:true') + '</script>' : result; } };
  const server = await createServer({ configFile:false, plugins:[plugin], root:__dirname, optimizeDeps:{noDiscovery:true}, server:{host:'127.0.0.1',port:0,fs:{allow:[process.cwd()]}},logLevel:'error' });
  await server.listen();
  const browser = await chromium.launch({headless:true,args:['--use-angle=swiftshader','--enable-unsafe-swiftshader']});
  try { const page = await browser.newPage(); page.on('console', message => console.log('browser:', message.text())); page.on('response', response => { if (response.status() >= 400) console.log('failed:', response.url(), response.status()); }); page.on('pageerror', error => console.error(error)); await page.goto(server.resolvedUrls.local[0]+'ktx2-decode.html'); await page.waitForFunction(() => window.proof !== undefined); const result = await page.evaluate(() => window.proof); if (!result.ok || result.width !== 8 || result.height !== 8 || !result.compressed || result.created !== 1 || result.terminated !== 1) throw Error(JSON.stringify(result)); console.log(JSON.stringify(result)); }
  finally { await browser.close(); await server.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
