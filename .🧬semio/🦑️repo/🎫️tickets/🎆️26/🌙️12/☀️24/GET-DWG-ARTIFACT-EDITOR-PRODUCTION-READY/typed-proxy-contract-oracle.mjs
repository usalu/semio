import {Database} from 'bun:sqlite';
import {strict as assert} from 'node:assert';
import Ajv from 'ajv';
const root='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/';
const contract=await Bun.file(root+'typed-proxy-retention-contract.json').json();
const fixture=await Bun.file(contract.sourceFixture).json();
const valid=new Ajv({strict:false}).compile(contract.graphicSchema);
function decodeGraphic(source){let at=0;const take=(n)=>{if(at+n>source.mainEnd)throw Error('boundary');let value=0;for(let i=0;i<n;i++)value=value*2+Number(source.bits[at++]);return value};if(take(1)===0)return null;const lengthBytes=take(3);let size=0;for(let i=0;i<lengthBytes;i++)size+=take(8)*2**(8*i);if(!Number.isSafeInteger(size)||size>Math.floor((source.mainEnd-at)/8))throw Error('boundary');const bytes=Array.from({length:size},()=>take(8));assert.equal(at,source.mainEnd);return bytes}
for(const c of contract.wireCases){const source=fixture.cases.find(x=>x.id===c.id);assert.ok(source);assert.equal(source.result,c.reject?'reject':'accept');if(c.reject)assert.throws(()=>decodeGraphic(source));else{assert.deepEqual(c.graphic,decodeGraphic(source));assert.deepEqual(c.graphic,source.graphic);if(c.graphic!==null)assert.ok(valid(c.graphic));assert.equal(c.loadedNotice,c.graphic!==null)}}
for(const bad of [[-1],[256],[1.5],['1']])assert.equal(valid(bad),false);
const db=new Database(':memory:');try{db.run('create table graphics (id integer primary key, bytes blob)');for(const c of contract.wireCases.filter(x=>!x.reject))db.run('insert into graphics (bytes) values (?)',[c.graphic===null?null:Uint8Array.from(c.graphic)]);assert.deepEqual(db.query('select typeof(bytes) as kind,length(bytes) as size,hex(bytes) as hex from graphics order by id').all(),[{kind:'null',size:null,hex:''},{kind:'blob',size:0,hex:''},{kind:'blob',size:3,hex:'0001FF'}])}finally{db.close()}
assert.ok(contract.lifecycle.every(c=>c.operation==='explicit-discard'||c.save==='reject'));assert.equal(contract.owner,'logicalObject.entityGraphic');console.log('typed proxy neutral ownership, bounds and independent SQLite parity verified');
