import {afterAll,beforeAll,expect,test} from 'bun:test';
import {chromium,type Browser} from 'playwright';
import {fileURLToPath} from 'node:url';
import schema from './draft-store.schema.json';
import vectors from './draft-store-cases.json';
import Ajv from 'ajv/dist/2020.js';

let browser:Browser;let server:ReturnType<typeof Bun.serve>;let origin:string;
beforeAll(async()=>{
 const build=await Bun.build({entrypoints:[fileURLToPath(new URL('./draft-store.ts',import.meta.url))],target:'browser'});
 if(!build.success)throw new Error(build.logs.join('\n'));
 const script=await build.outputs[0]!.text();
 server=Bun.serve({port:0,fetch(request){return new URL(request.url).pathname==='/draft-store.js'?new Response(script,{headers:{'content-type':'text/javascript'}}):new Response('<!doctype html><title>IFC draft test</title>',{headers:{'content-type':'text/html'}});}});
 origin=server.url.origin;browser=await chromium.launch({channel:"chromium",headless:true});
});
afterAll(async()=>{await browser?.close();server?.stop(true);});

test('stores one independently cloned draft only after IndexedDB completes',async()=>{
 const context=await browser.newContext();try{const page=await context.newPage();await page.goto(origin);
 const result=await page.evaluate(async()=>{
  const api=await import(String('/draft-store.js')) as typeof import('./draft-store.ts');const initial=await api.loadIfcDraft();let completed=false;
  const original=IDBDatabase.prototype.transaction;IDBDatabase.prototype.transaction=function(...args){const tx=original.apply(this,args);tx.addEventListener('complete',()=>completed=true);return tx;};
  const commands=[{kind:'set',id:'17',value:'Wall'}];
  try{const saving=api.saveIfcDraft({version:1,edition:'IFC4X3_ADD2',source:new Blob([new Uint8Array([0,1,127,255])],{type:'application/step'}),filename:'wall.ifc',commands});commands[0].value='late change';await saving;}finally{IDBDatabase.prototype.transaction=original;}
  const committed=completed,loaded=await api.loadIfcDraft();if(!loaded)throw new Error('missing draft');const bytes=[...new Uint8Array(await loaded.source.arrayBuffer())];
  (loaded.commands[0] as {value:string}).value='changed';const again=await api.loadIfcDraft();if(!again)throw new Error('missing draft');return{initial:initial===undefined,committed,version:again.version,edition:again.edition,filename:again.filename,type:again.source.type,bytes,value:(again.commands[0] as {value:string}).value};
 });
 expect(result).toEqual({initial:true,committed:true,version:1,edition:'IFC4X3_ADD2',filename:'wall.ifc',type:'application/step',bytes:[0,1,127,255],value:'Wall'});
 }finally{await context.close();}
});

test('rejects invalid envelopes, unavailable storage and corrupted stored data',async()=>{
 const context=await browser.newContext();try{const page=await context.newPage();await page.goto(origin);
 const result=await page.evaluate(async storage=>{
  const api=await import(String('/draft-store.js')) as typeof import('./draft-store.ts');const valid={version:1,edition:'IFC4',source:new Blob(['valid']),filename:'x.ifc',commands:[]};
  const invalid=[{...valid,version:2},{...valid,edition:'IFC4X3'},{...valid,source:'bytes'},{...valid,filename:''},{...valid,filename:'a'.repeat(1025)},{...valid,commands:Array(16385).fill(null)},{...valid,extra:true}];
  const refused=[];for(const row of invalid){try{await api.saveIfcDraft(row as unknown as Parameters<typeof api.saveIfcDraft>[0]);refused.push(false)}catch{refused.push(true)}}
  const descriptor=Object.getOwnPropertyDescriptor(globalThis,'indexedDB');Object.defineProperty(globalThis,'indexedDB',{configurable:true,value:undefined});let unavailable=false;try{await api.loadIfcDraft()}catch{unavailable=true}finally{if(descriptor)Object.defineProperty(globalThis,'indexedDB',descriptor)}
  await api.saveIfcDraft(valid as Parameters<typeof api.saveIfcDraft>[0]);const db=await new Promise<IDBDatabase>((resolve,reject)=>{const request=indexedDB.open(storage.database,storage.version);request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error)});
  const corrupted=[];for(const value of [{...valid,version:2},undefined]){
   await new Promise((resolve,reject)=>{const tx=db.transaction(storage.store,'readwrite');tx.objectStore(storage.store).put(value,storage.key);tx.oncomplete=resolve;tx.onabort=()=>reject(tx.error)});
   try{await api.loadIfcDraft();corrupted.push(false)}catch{corrupted.push(true)}
  }db.close();return{refused,unavailable,corrupted};
 },schema['x-storage']);
 expect(result).toEqual({refused:Array(7).fill(true),unavailable:true,corrupted:[true,true]});
 }finally{await context.close();}
});

test('abort during open and after put preserves the committed draft',async()=>{
 const context=await browser.newContext();try{const page=await context.newPage();await page.goto(origin);
 const result=await page.evaluate(async()=>{
  const api=await import(String('/draft-store.js')) as typeof import('./draft-store.ts');const draft=(name:string)=>({version:1 as const,edition:'IFC2X3' as const,source:new Blob([name]),filename:name,commands:[]});await api.saveIfcDraft(draft('before.ifc'));
  const early=new AbortController();early.abort();let earlyRefused=false;try{await api.loadIfcDraft(early.signal)}catch{earlyRefused=true}
  const opening=new AbortController();const pending=api.loadIfcDraft(opening.signal);opening.abort();let openRefused=false;try{await pending}catch{openRefused=true}
  const controller=new AbortController(),put=IDBObjectStore.prototype.put;IDBObjectStore.prototype.put=function(...args){const request=put.apply(this,args);controller.abort();return request;};let writeRefused=false;try{await api.saveIfcDraft(draft('after.ifc'),controller.signal)}catch{writeRefused=true}finally{IDBObjectStore.prototype.put=put;}
  const final=await api.loadIfcDraft();if(!final)throw new Error('missing draft');return{earlyRefused,openRefused,writeRefused,filename:final.filename,content:await final.source.text()};
 });
 expect(result).toEqual({earlyRefused:true,openRefused:true,writeRefused:true,filename:'before.ifc',content:'before.ifc'});
 }finally{await context.close();}
});

test('neutral envelope limits agree with independent JSON Schema validation',async()=>{
 const ajv=new Ajv({strict:false});ajv.addKeyword({keyword:'x-maxUtf16CodeUnits',type:'string',schemaType:'number',validate:(maximum:number,value:string)=>value.length<=maximum});const validate=ajv.compile(schema);
 const context=await browser.newContext();try{const page=await context.newPage();await page.goto(origin);
 const accepted=await page.evaluate(async rows=>{const api=await import(String('/draft-store.js')) as typeof import('./draft-store.ts');const results=[];for(const row of rows){try{await api.saveIfcDraft({version:row.version,edition:row.edition,source:new Blob([]),filename:(row.character??'x').repeat(row.filenameLength),commands:Array(row.commandCount).fill(null)} as Parameters<typeof api.saveIfcDraft>[0]);results.push(true)}catch{results.push(false)}}return results},vectors.cases);
 for(const [index,row] of vectors.cases.entries()){const candidate={version:row.version,edition:row.edition,source:{},filename:(row.character??'x').repeat(row.filenameLength),commands:Array(row.commandCount).fill(null)};expect(validate(candidate)).toBe(row.accepted);expect(accepted[index]).toBe(row.accepted);}
 }finally{await context.close();}
});

test('uses standard transaction completion when strict durability options are unsupported',async()=>{
 const context=await browser.newContext();try{const page=await context.newPage();await page.goto(origin);
 const result=await page.evaluate(async()=>{const api=await import(String('/draft-store.js')) as typeof import('./draft-store.ts');const original=IDBDatabase.prototype.transaction;let fallback=false;IDBDatabase.prototype.transaction=function(...args){if(args.length===3){fallback=true;throw new TypeError('unsupported durability option')}return original.apply(this,args)};try{await api.saveIfcDraft({version:1,edition:'IFC4',source:new Blob(['ok']),filename:'x.ifc',commands:[]})}finally{IDBDatabase.prototype.transaction=original}const value=await api.loadIfcDraft();if(!value)throw new Error('missing draft');return{fallback,content:await value.source.text()}});
 expect(result).toEqual({fallback:true,content:'ok'});
 }finally{await context.close();}
});

test('stores exact fallback chunks when IndexedDB refuses Blob records and cancels before replacement', async () => {
  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    await page.goto(origin);
    const result = await page.evaluate(async () => {
      const api = await import(String('/draft-store.js')) as typeof import('./draft-store.ts');
      const input = new Uint8Array(262147);
      input.set([13, 10, 255], 262144);
      const record = { version: 1 as const, edition: 'IFC4X3_ADD2' as const, source: new Blob([input], { type: 'application/step' }), filename: 'original.ifc', commands: [{ id: 16n }] };
      const original = IDBObjectStore.prototype.put;
      const progress: number[] = [];
      let blobRefusals = 0;
      IDBObjectStore.prototype.put = function (value, key) {
        if (value?.source instanceof Blob) {
          blobRefusals++;
          throw new DOMException('Cannot persist a Blob in this context', 'UnknownError');
        }
        return original.call(this, value, key);
      };
      let cancelled = false;
      try {
        await api.saveIfcDraft(record, undefined, completed => progress.push(completed));
        const abort = new AbortController();
        try {
          await api.saveIfcDraft({ ...record, filename: 'discarded.ifc' }, abort.signal, () => abort.abort());
        } catch { cancelled = true; }
      } finally { IDBObjectStore.prototype.put = original; }
      const snapshot = await api.loadIfcDraft();
      if (!snapshot) throw new Error('missing committed draft');
      const bytes = new Uint8Array(await snapshot.source.arrayBuffer());
      return { blobRefusals, cancelled, progress, matches: bytes.length === input.length && bytes.every((byte, index) => byte === input[index]),
        type: snapshot.source.type, filename: snapshot.filename, command: String((snapshot.commands[0] as { id: bigint }).id) };
    });
    expect(result).toEqual({ blobRefusals: 2, cancelled: true, progress: [262147], matches: true, type: 'application/step', filename: 'original.ifc', command: '16' });
  } finally { await context.close(); }
});
