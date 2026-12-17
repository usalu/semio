/** 📨 Checks the exact staged prefix function with worker-owned and shared input. */
const ts=require('typescript');
const assert=require('node:assert/strict');
const {readFileSync}=require('node:fs');
const {MessageChannel}=require('node:worker_threads');
const source=readFileSync(0,'utf8');
const raw=source.match(/const BACKBONE_WORKER_WIRE_MAGIC *=.*?;/)?.[0];
assert.ok(raw);
const declaration=source.match(/function withWireMagic\([\s\S]*?\n}/)?.[0];
assert.ok(declaration);
const {outputText}=ts.transpileModule(raw+'\n'+declaration+'\nreturn {withWireMagic,BACKBONE_WORKER_WIRE_MAGIC};',{compilerOptions:{target:ts.ScriptTarget.ESNext}});
const {withWireMagic,BACKBONE_WORKER_WIRE_MAGIC}=new Function(outputText)();
(async()=>{
 for(const Storage of [ArrayBuffer,SharedArrayBuffer]){
  const store=new Uint8Array(new Storage(9));
  store.set([37,41,43],2);
  const bytes=store.subarray(2,5);
  const wire=withWireMagic(bytes);
  const expected=Buffer.concat([Buffer.of(BACKBONE_WORKER_WIRE_MAGIC),Buffer.of(37,41,43)]);
  assert.equal(wire.buffer.constructor,ArrayBuffer);
  assert.notEqual(wire.buffer,bytes.buffer);
  assert.deepEqual(Buffer.from(wire),expected);
  const {port1,port2}=new MessageChannel();
  const received=new Promise(resolve=>port2.once('message',resolve));
  port1.postMessage({wire},[wire.buffer]);
  assert.equal(wire.byteLength,0);
  assert.deepEqual(Buffer.from((await received).wire),expected);
  assert.deepEqual([...bytes],[37,41,43]);
  port1.close(); port2.close();
 }
 console.log('Exact codec prefix transferred owned storage for ordinary and shared input; independent Buffer expectations matched.');
})().catch(err=>{process.exitCode=1;console.error(err)});
