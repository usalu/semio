const fs = require('node:fs')
const Ajv = require('ajv')
const draft2020 = require('ajv/dist/2020')
const files = fs.readFileSync(0,'utf8').trim().split('\n')
let matched=0, failed=0
for(const file of files) {
 const fixture=file.replace(/\.schema\.json$/,'.json')
 if(!fs.existsSync(fixture)) continue
 matched++
 try {
  const schema=JSON.parse(fs.readFileSync(file,'utf8'))
  const validator=new (schema.$schema?.includes('2020')?draft2020:Ajv)({strict:false,validateFormats:false})
  const raw=JSON.parse(fs.readFileSync(fixture,'utf8'))
  if(file.endsWith('/offset-ack.schema.json')) {
   const dir=require('node:path').dirname(file)
   const definitions=path=>JSON.parse(fs.readFileSync(dir+'/../../'+path,'utf8')).definitions
   schema.definitions={Chunk:definitions('🧬️schema/🔣️.json').Chunk,Ack:definitions('🌊️stream/🧬️session.json').accepted}
  }
  const verify=validator.compile(schema)
  const check=(input,expected=true)=>{
   if(verify(input)!==expected) throw Error(JSON.stringify(verify.errors??input))
  }
  if(schema.type==='object'&&Array.isArray(raw)) raw.forEach(row=>check(row))
  else if(file.endsWith('/projection-capture.schema.json')) raw.cases.forEach(row=>check(row.capture,row.valid))
  else if(file.endsWith('cad-reference.schema.json')) raw.cases.forEach(row=>check(row.output,row.accepted))
  else if(file.endsWith('📏limits.schema.json')) raw.reads.forEach(row=>check(row))
  else if(file.endsWith('/type-input.schema.json')&&schema.title==='Caller Authored Required Reference Type Inputs') {
    for(const row of raw.cases) check({$ifcType:raw.target,$ifcInputs:row.inputs},!['zero-id','noncanonical-id'].includes(row.id))
  } else if(schema.title==='Layout Original Query') {
    const response=validator.compile(schema.$defs.response)
    for(const row of raw.cases) {
     check({link:row.link})
     if(!response(row.expect==='invalid'?null:row.state?{state:row.state}:{state:'available',blake3:row.hash.slice(7)})) throw Error(row.id)
    }
  } else check(raw)
 } catch(e) {failed++; console.log(file,e.message.slice(0,200))}
}
console.log({matched,failed})
process.exitCode=failed?1:0
