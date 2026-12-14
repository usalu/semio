const fs=require('node:fs/promises'),path=require('node:path'),crypto=require('node:crypto'),assert=require('node:assert/strict');
const {stripTypeScriptTypes}=require('node:module');
const {pathToFileURL}=require('node:url');
const base='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build';
(async()=>{
 const {captureWasmPackageInventoryV1}=await import(pathToFileURL(path.resolve(base,'📋️inventory/🟦️.ts')).href);
 const {renderWasmPackageManifestV1,readWasmDiscoveryObservationV1}=await import(pathToFileURL(path.resolve(base,'📋️manifest/🟦️.ts')).href);
 const source=await fs.readFile(path.join(base,'🟦️.ts'),'utf8'),code=stripTypeScriptTypes(source.slice(source.indexOf('declare const wasmPackageBrand:')),{mode:'transform'}).replace(/^export /gm,'');
 const observe=async file=>{const bytes=await fs.readFile(file);return{path:file,sha256:crypto.createHash('sha256').update(bytes).digest('hex'),byteLength:bytes.length};};
 const noOp=()=>{},deps={lstat:fs.lstat,observePhysicalFileV1:observe,FileObservationErrorV1:class extends Error{},refuseProcessV1:()=>Error('bytes changed'),captureWasmPackageInventoryV1,withArtifactDescriptorSlotV1:body=>body(),requireIssuedResourceControlV1:noOp,requireNativeStorageReservationV1:noOp,requireNativeStoragePathV1:noOp,validateJsonSchemaSubset:()=>[],checkResourceLeaseControl:noOp,withIssuedResourceOperationV1:(_,body)=>body(),sourceSchema:{properties:{maximumFiles:{const:16},maximumBytes:{const:4096},chunkBytes:{const:16},maximumPendingOperations:{const:4}},definitions:{}}};
 const {consume,task}=new Function(...Object.keys(deps),code+';return {consume:consumeProducedWasmPackageV1,task:withProducedWasmPackageTaskV1};')(...Object.values(deps));
 const root=path.resolve('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated/inventory');await fs.mkdir(root,{recursive:true});
 try{
  const file=path.join(root,'module.js'),rows=[],control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish:async()=>{},yieldContinuation:async()=>{}};await fs.writeFile(file,'actual');
  const options={storage:{backing:{root},recheck:async()=>{}},control,logPrefix:'test',report:value=>rows.push(value),consume:token=>task(token,async view=>{assert.equal(view.inventory.files[0].sha256,crypto.createHash('sha256').update('actual').digest('hex'));assert.equal(view.inventory.files[0].bytes,6);assert.ok(Object.isFrozen(view.inventory));})};
  await consume(new Map([['module.js',file]]),{},options,noOp,{version:1},async()=>{});assert.match(rows[0],/output inventory [a-f0-9]{64} files=1/);
  const observation=[{path:'src/optional.rs',kind:'absent'}],sha256=crypto.createHash('sha256').update(JSON.stringify({version:1,rows:observation})).digest('hex'),manifest=path.join(root,'package.json'),body=renderWasmPackageManifestV1({name:'fixture',files:['module.js']},{version:1,sha256,paths:1,rows:observation},1048576);await fs.writeFile(manifest,body);
  const metadata={...options,consume:token=>task(token,async view=>{const member=view.inventory.files.find(row=>row.name==='package.json');assert.equal(member.sha256,crypto.createHash('sha256').update(body).digest('hex'));assert.equal(readWasmDiscoveryObservationV1(JSON.parse(body).semioWasmDiscovery).absent,1);})};
  await consume(new Map([['module.js',file],['package.json',manifest]]),{},metadata,noOp,{version:1},async()=>{});
  const failure={...options,consume:token=>task(token,async()=>{await fs.writeFile(file,'mutate');})};await assert.rejects(consume(new Map([['module.js',file]]),{},failure,noOp,{version:1},async()=>{}));
  console.log('live WASM package inventory checks passed');
 }finally{await fs.rm(root,{recursive:true,force:true});}
})().catch(error=>{console.error(error);process.exitCode=1;});
