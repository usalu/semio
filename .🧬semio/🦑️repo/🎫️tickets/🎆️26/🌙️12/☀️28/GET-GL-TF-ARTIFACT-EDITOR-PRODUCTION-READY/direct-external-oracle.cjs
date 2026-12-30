const fs=require('node:fs'),assert=require('node:assert/strict');
const validator=require('gltf-validator'),{toByteArray}=require('base64-js');
(async()=>{const f=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));for(const c of f.cases){const bytes=Buffer.from(c.bytes);assert.deepEqual(Buffer.from(toByteArray(c.payload.split(';base64,')[1])),bytes);const glb=c.name.endsWith('.glb');let doc;
if(glb){assert.equal(bytes.toString('ascii',0,4),'glTF');assert.equal(bytes.readUInt32LE(8),bytes.length);const n=bytes.readUInt32LE(12);doc=JSON.parse(bytes.subarray(20,20+n).toString());const o=20+n;assert.equal(bytes.toString('ascii',o+4,o+8),'BIN\0');assert.deepEqual([...bytes.subarray(o+8,o+11)],[1,2,3]);}
else doc=JSON.parse(bytes.toString());
if(c.kind==='self-buffer')assert.equal(doc.buffers[0].uri,'scene.gltf?rev=1');if(c.kind==='missing')assert.equal(doc.buffers[0].uri,'missing.bin');if(c.kind==='self-image-bin')assert.equal(doc.images[0].uri,'scene.glb');
const report=await validator.validateBytes(bytes,{format:glb?'glb':'gltf',externalResourceFunction:(uri)=>uri.startsWith('scene.')?Promise.resolve(bytes):Promise.reject(Error('not present'))});const errors=report.issues.messages.filter(x=>x.severity===0).map(x=>x.code);assert.deepEqual(errors,c.kind==='self-buffer'?['IO_ERROR']:c.kind==='missing'?['IO_ERROR','IO_ERROR']:[]);
}console.log(`Khronos validator + base64-js: ${f.cases.length} direct external cases passed`);})().catch(e=>{console.error(e);process.exit(1)});
