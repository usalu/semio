import assert from 'node:assert/strict'

const root='http://127.0.0.1:4380/api/'
const info=await fetch(root+'info').then(response=>response.json())
assert.equal(info.role,'studio')
const personas=['Mira Engel','Jan Lenz','Ida Weiß']
for(const [i,name] of personas.entries()){
 const token=info.accounts?.[name]
 assert(token)
 const headers={Authorization:'Bearer '+token,'Content-Type':'application/json'}
 const state=async()=>fetch(root+'state',{headers}).then(response=>response.json())
 const {designs}=await state()
 const samples=designs.filter(design=>[0,1].some(j=>design.key==='sample'+i+j)&&design.revision===1)
 for(const design of samples){
  if(design.result.thermal)continue
  const command={action:'check',key:design.key,request:'hull-2026-12-29-'+design.key}
  const response=await fetch(root+'command',{method:'POST',headers,body:JSON.stringify(command),signal:AbortSignal.timeout(60000)})
  assert.equal(response.status,200)
 }
 const checked=(await state()).designs.filter(design=>samples.some(sample=>sample.key===design.key&&sample.revision===design.revision))
 for(const {name,result,revision} of checked){
  assert(result?.thermal&&Number.isFinite(result.primary))
  assert(result.thermal.openings.length>0&&Number.isFinite(result.UA))
  console.log(name,revision,result.thermal.openings.length,result.thermal.uncovered.toFixed(2),result.UA.toFixed(2))
 }
}
