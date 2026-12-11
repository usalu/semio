import { test,expect } from 'bun:test';
import { createServer,request } from 'node:http';
import { mkdtempSync,mkdirSync,writeFileSync,rmSync,readFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { gunzipSync } from 'node:zlib';
import { staticDirMountVitePlugins } from '../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🟦️.ts';
import { reactModuleDeliveryV1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🗜️module-delivery/🟦️.ts';
import { linkedHubModuleGuardV1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🔗️hub-source/🟦️.ts';
import fixture from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🗜️module-delivery/🧪️tests/🧫️fixtures/🔣️.json';

test('closed mount roster enables only local React component routes',()=>{for(const row of fixture.cases)expect(!!reactModuleDeliveryV1(row.command as 'serve'|'build',row.renderer,fixture.pluginRoute,fixture.extensionRoute,fixture.components,row.route)).toBe(row.gzip)});

test('actual static mounts negotiate and linked Hub guard keeps priority',async()=>{
 const root=mkdtempSync(join(tmpdir(),'semio-react-gzip-'));const bytes=Buffer.alloc(1048576,71);for(const n of ['selected','other','vendor','extension']){mkdirSync(join(root,n));writeFileSync(join(root,n,'asset.wasm'),bytes);writeFileSync(join(root,n,'asset.wasm.gz.bin'),bytes)}
 const specs=[{kind:'static-dir' as const,route:'/🔌️plugin-modules/selected',root:'selected'},{kind:'static-dir' as const,route:'/🔌️plugin-modules/other',root:'other'},{kind:'static-dir' as const,route:'/🔌️plugin-modules/vendor',root:'vendor'},{kind:'static-dir' as const,route:'/🧩️extension-modules',root:'extension'}];
 const middleware:any[]=[];const fake={middlewares:{use:(f:any)=>middleware.push(f)}};linkedHubModuleGuardV1('/🔌️plugin-modules/selected').configureServer(fake);for(const plugin of staticDirMountVitePlugins(root,specs,spec=>reactModuleDeliveryV1('serve','react',fixture.pluginRoute,fixture.extensionRoute,fixture.components,spec.route)))if(plugin.apply!=='build')plugin.configureServer!(fake as any);
 let peer='192.0.2.1';const server=createServer((req,res)=>{Object.defineProperty(req.socket,'remoteAddress',{value:peer,configurable:true});let i=0;const next=()=>{const fn=middleware[i++];if(fn)fn(req,res,next);else{res.statusCode=404;res.end()}};next()});
 await new Promise<void>(r=>server.listen(0,'127.0.0.1',r));const address=server.address();if(!address||typeof address==='string')throw Error('missing port');
 const get=(path:string,headers:Record<string,string>={})=>new Promise<{status:number,headers:Record<string,any>,body:Buffer}>((resolve,reject)=>{const req=request({host:'127.0.0.1',port:address.port,path:encodeURI(path),headers},res=>{const chunks:Buffer[]=[];res.on('data',c=>chunks.push(c));res.on('end',()=>resolve({status:res.statusCode!,headers:res.headers,body:Buffer.concat(chunks)}));res.on('error',reject)});req.on('error',reject);req.end()});
 try {
  const blocked=await get('/🔌️plugin-modules/selected/asset.wasm',{'accept-encoding':'gzip'});expect(blocked.status).toBe(404);expect(blocked.headers['x-semio-dev-module-source']).toBe('external-hub');
  for(const path of ['/🔌️plugin-modules/other/asset.wasm','/🧩️extension-modules/asset.wasm']){const gz=await get(path,{'accept-encoding':'gzip'});expect(gz.status).toBe(200);expect(gz.headers['content-encoding']).toBe('gzip');expect(gz.headers['content-type']).toBe('application/wasm');expect(gz.headers['content-length']).toBeUndefined();expect(gz.headers.vary).toContain('Accept-Encoding');expect(gunzipSync(gz.body)).toEqual(bytes);const hit=await get(path,{'accept-encoding':'gzip','if-none-match':gz.headers.etag});expect(hit.status).toBe(304);expect(hit.headers.vary).toContain('Accept-Encoding');expect(hit.body.length).toBe(0);const raw=await get(path);expect(raw.headers.etag).not.toBe(gz.headers.etag);expect(raw.headers['content-length']).toBe(String(bytes.length));expect(raw.headers.vary).toContain('Accept-Encoding');expect(raw.body).toEqual(bytes);const refused=await get(path,{'accept-encoding':'gzip;q=0, *;q=1'});expect(refused.headers['content-encoding']).toBeUndefined();expect(refused.body).toEqual(bytes)}
  const baked=await get('/🔌️plugin-modules/other/asset.wasm.gz.bin',{'accept-encoding':'gzip'});expect(baked.headers['content-encoding']).toBeUndefined();expect(baked.body).toEqual(bytes);
  const vendor=await get('/🔌️plugin-modules/vendor/asset.wasm',{'accept-encoding':'gzip'});expect(vendor.headers['content-encoding']).toBeUndefined();expect(vendor.body).toEqual(bytes);peer='127.0.0.1';const local=await get('/🔌️plugin-modules/other/asset.wasm',{'accept-encoding':'gzip'});expect(local.headers['content-encoding']).toBeUndefined();expect(local.body).toEqual(bytes);
 } finally {await new Promise<void>(r=>server.close(()=>r()));rmSync(root,{recursive:true,force:true})}
});

test('React configuration keeps Hub guard before the opt-in mount table',()=>{
 const config=readFileSync(new URL('../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts',import.meta.url),'utf8');
 expect(config.indexOf('...(linkedHubGuard ? [linkedHubGuard]')).toBeLessThan(config.indexOf('reactModuleDeliveryV1(command, renderer'));
 expect(config).toContain('const pluginModuleDirNames = [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY, ...componentModuleDirNames]');
 expect(config).toContain('componentModuleDirNames.filter(name => ![PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY, MODULE_VENDOR_DIRECTORY].includes(name))');
 expect(config).toContain('componentDeliveryNames, spec.route');
 expect(config).toContain('...(productionComponents ? [productionBrowserArtifactsVitePlugin');
});
