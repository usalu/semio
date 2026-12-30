import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {makeFixture} from './ifc-earlier-private-label-fixture.ts';
import cases from './ifc-earlier-logical-cases.json';
const bundle=resolve(import.meta.dirname,'🗑️generated/ifc-earlier-logical-worker.js'),bytes=await readFile(bundle),worker=new Worker(bundle,{type:'module'}),pkg=resolve(import.meta.dirname,'🗑️generated/web-ifc-proof'),web=createRequire(resolve(pkg,'package.json'))(resolve(pkg,'web-ifc-api-node.js')),api=new web.IfcAPI();
await api.Init();
const send=(data:unknown,kind:string)=>new Promise<any>((accept,reject)=>{const timer=setTimeout(()=>reject(Error('worker timeout')),20000);worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message));};worker.onmessage=e=>{const r=e.data;if(r.kind==='progress')return;clearTimeout(timer);worker.onmessage=null;r.kind===kind?accept(r):reject(Error('unexpected '+r.kind+' '+r.message));};worker.postMessage(data);});
try {for(const edition of ['IFC4','IFC2X3'] as const)for(const row of cases){
 const before=`IFCLOGICAL(.${row.before}.)`,after=`IFCLOGICAL(.${row.after}.)`,source='\ufeff'+(await makeFixture(edition)).replace("IFCLABEL('Reference A')",'/* retained */'+before).replace(/\r?\n/g,'\r\n'),blob=new Blob([source]),address={product:edition==='IFC4'?30n:17n,set:9002n,relation:9003n,property:9001n},edit={kind:'setPrivateScalar',...address,value:{kind:'logical',value:row.after}};
 let opened=await send({kind:'open',edition,source:blob,preview:false,replay:[]},'opened'),rev=opened.state.revision,proof=await send({kind:'property-scalar-eligibility',revision:rev,requestId:'q',...address,expected:'IFCLOGICAL'},'property-scalar-eligibility');assert.deepEqual(proof.value,{kind:'logical',value:row.before});
 let applied=await send({kind:'edit',revision:rev,edit},'edited');rev=applied.state.revision;const save=async()=>Buffer.from(await (await send({kind:'export',revision:rev},'exported')).file.arrayBuffer()),changed=await save();assert.deepEqual(changed,Buffer.from(source.replace(before,after)));
 const model=api.OpenModel(changed);try{const value=api.GetLine(model,9001).NominalValue;assert.equal(value.value,row.after==='T'?true:row.after==='F'?false:undefined);}finally{api.CloseModel(model);}
 await send({kind:'edit',revision:opened.state.revision,edit},'error');applied=await send({kind:'edit',revision:rev,edit:{kind:'undo'}},'edited');rev=applied.state.revision;assert.deepEqual(await save(),Buffer.from(source));applied=await send({kind:'edit',revision:rev,edit:{kind:'redo'}},'edited');rev=applied.state.revision;assert.deepEqual(await save(),changed);opened=await send({kind:'open',edition,source:blob,preview:false,replay:[edit]},'opened');rev=opened.state.revision;assert.deepEqual(await save(),changed);
 await send({kind:'edit',revision:rev,edit:{...edit,value:{kind:'boolean',value:true}}},'error');assert.deepEqual(await save(),changed);
 if(row.before==='U')for(const variant of ['property-shared','set-shared','relation-shared','type-owned','property-dependency','wrong-type']){const refused=(await makeFixture(edition,variant)).replace("IFCLABEL('Reference A')",before),reopened=await send({kind:'open',edition,source:new Blob([refused]),preview:false,replay:[]},'opened'),r=reopened.state.revision;await send({kind:'property-scalar-eligibility',revision:r,requestId:'refuse',...address,expected:'IFCLOGICAL'},'error');await send({kind:'edit',revision:r,edit},'error');assert.equal(await (await send({kind:'export',revision:r},'exported')).file.text(),refused);}
 console.log(JSON.stringify({edition,...row,workerSha256:createHash('sha256').update(bytes).digest('hex')}));
}} finally {worker.terminate();api.Dispose();}
