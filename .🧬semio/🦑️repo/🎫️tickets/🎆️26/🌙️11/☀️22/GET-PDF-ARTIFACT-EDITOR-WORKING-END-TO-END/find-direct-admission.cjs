const assert=require('node:assert/strict');
const fs=require('node:fs');
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/';
const src=fs.readFileSync(base+'🖼️page/🎬️actions/🦀️.rs','utf8');
for(const anchor of ['args: Option<&semio_framework_value::DslValue>','Some(semio_framework_value::DslValue::Object(entries))','return Ok(PdfPageEdit { action: action.into(), payload: Value::Object(fields).to_string() })','view if is_view_action(view)']) assert(src.includes(anchor),anchor);
const fields=['base','case','end','instance','object','page','query','replacement','start','window'];
function encode(entries) {
 if(!Array.isArray(entries)||entries.length!==fields.length) return null;
 const result=Object.create(null);
 for(const pair of entries) {if(!Array.isArray(pair)||pair.length!==2||!fields.includes(pair[0])||Object.hasOwn(result,pair[0])) return null;result[pair[0]]=pair[1];}
 if(typeof result.base!=='string'||!/^[0-9a-f]{64}$/.test(result.base)||typeof result.instance!=='string'||!result.instance||typeof result.window!=='string'||!result.window||typeof result.object!=='string'||!result.object||typeof result.query!=='string'||!result.query||typeof result.replacement!=='string'||typeof result.case!=='boolean'||![result.page,result.start,result.end].every(Number.isSafeInteger)||result.page<1||result.start<0||result.end<=result.start) return null;
 return JSON.stringify(Object.fromEntries(fields.map(k=>[k,result[k]])));
}
function admit(wire,operation,context,renderTransient) {
 if(!wire||!operation||!context||!context.view||!renderTransient||!context.transient) return false;
 let v;try{v=JSON.parse(wire)}catch{return false}
 if(encode(Object.entries(v))!==wire) return false;
 return v.instance===operation.instance && v.instance===context.instance && v.base===operation.base && v.base===context.base && v.window===context.view.window && renderTransient.token===context.transient.token && JSON.stringify(renderTransient.displayed)===JSON.stringify(context.transient.displayed) && JSON.stringify(renderTransient.displayed)===JSON.stringify({page:v.page,object:v.object,start:v.start,end:v.end,query:v.query,case:v.case,replacement:v.replacement});
}
const hit={page:1,object:'o',start:2,end:4,query:'İ',case:false,replacement:'X'};
const data={base:'ab'.repeat(32),instance:'7',window:'w',...hit};
const wire=encode(Object.entries(data));assert(wire);assert.equal(encode(Object.entries(JSON.parse(wire))),wire);
for(const entries of [Object.entries(data).slice(1),[...Object.entries(data),['base',data.base]],Object.entries({...data,base:'ab'}),Object.entries({...data,end:2}),Object.entries({...data,page:1.5})]) assert.equal(encode(entries),null);
const op={instance:'7',base:data.base},ctx={instance:'7',base:data.base,view:{window:'w'},transient:{token:'hypothetical-authoritative-token',displayed:hit}},render={token:'hypothetical-authoritative-token',displayed:hit};
assert(admit(wire,op,ctx,render));assert(!admit(wire,op,ctx,null));assert(!admit(wire,op,{...ctx,view:null},render));assert(!admit(wire,op,{...ctx,transient:null},render));assert(!admit(wire,{...op,base:'cd'.repeat(32)},ctx,render));assert(!admit(wire,op,{...ctx,view:{window:'other'}},render));assert(!admit(wire,op,{...ctx,transient:{...ctx.transient,token:'new'}},render));
console.log('4 real Dsl-boundary source anchors, canonical model round trip and admission negative controls passed');
