import assert from 'node:assert/strict'
import {resolve4,resolve6} from 'node:dns/promises'

const publicHost='entwerfen.mit-bestand.de'
const base='http://127.0.0.1:4380'
const info=await fetch(base+'/api/info',{signal:AbortSignal.timeout(3000)}).then(r=>r.json())
const profiles=Object.entries(info.accounts)
assert.equal(profiles.length,3)
let designs=0
let federatedDocuments=0
for(const [profile,token] of profiles){
 const headers={Authorization:'Bearer '+token}
 const response=await fetch(base+'/api/state',{headers,signal:AbortSignal.timeout(8000)})
 assert.equal(response.status,200)
 const state=await response.json()
 assert.equal(state.user,profile)
 assert.equal(state.sites.length,3)
 assert.equal(new Set(state.items.map(p=>p.type)).size,6)
 assert.equal(state.items.length,36)
 assert(state.items.some(p=>p.installed))
 assert(state.items.every(p=>p.locations.length&&p.documents.length&&p.evidence&&p.source))
 assert(state.items.some(p=>p.locations.length>1&&p.locations.every(l=>Number.isFinite(l.lat)&&Number.isFinite(l.lon))))
 if(federatedDocuments===0){
  for(const site of state.sites){
   const item=state.items.find(p=>p.site.id===site.id)
   assert(item)
   const expected=item.documents[0]
   assert.equal(expected.kind,'report')
   assert.equal(expected.data,undefined)
   const path='/api/file/'+item.ref+'/0'
   assert.equal((await fetch(base+path,{signal:AbortSignal.timeout(3000)})).status,401)
   const file=await fetch(base+path,{headers,signal:AbortSignal.timeout(6000)})
   assert.equal(file.status,200)
   const {data,...metadata}=await file.json()
   assert.deepEqual(metadata,expected)
   assert(Buffer.from(data,'base64').subarray(0,5).equals(Buffer.from('%PDF-')))
   federatedDocuments++
  }
 }
 assert(state.designs.filter(d=>d.result).length>=2)
 for(const design of state.designs){
  if(!design.result)continue
  const {beams,primary,carbon,frame,sliding,overturning}=design.result
  assert(beams.length>0&&beams.every(b=>Number.isFinite(b.bending)&&Number.isFinite(b.service)))
  assert(Number.isFinite(primary)&&Number.isFinite(carbon))
  assert(frame.nodes.length&&frame.reactions.length)
  assert(Number.isFinite(sliding)&&Number.isFinite(overturning))
  designs++
 }
}
assert(designs>=6)
for(const port of [4381,4382,4383]){
 const response=await fetch('http://127.0.0.1:'+port+'/api/state',{signal:AbortSignal.timeout(3000)})
 assert.equal(response.status,401)
}
const measurements='measurements' in info.contract,measurementRevision=info.contract.stock.includes('measure')
const documentSchema=info.contract.document?.required.includes('modified')===true
console.log(JSON.stringify({profiles:profiles.length,assessedDesigns:designs,warehouses:3,items:36,typologies:6,federatedDocuments,measurements,measurementRevision,documentSchema}))
if(process.argv.includes('--require-measure'))assert(measurements&&measurementRevision,'Measurement revision is missing from this release')
if(process.argv.includes('--require-document'))assert(documentSchema,'Document contract is missing from this release')
const dns=await Promise.allSettled([resolve4(publicHost),resolve6(publicHost)])
const publicAddressResolved=dns.some(r=>r.status==='fulfilled'&&r.value.length)
console.log(JSON.stringify({publicHost,publicAddressResolved,dns:dns.map(r=>r.status==='rejected'?r.reason.code:r.value.length)}))
if(process.argv.includes('--require-public'))assert(publicAddressResolved,'The public platform hostname does not resolve')
if(publicAddressResolved){
 const result=await fetch('https://'+publicHost+'/api/info',{signal:AbortSignal.timeout(6000),redirect:'error'})
 assert.equal(result.status,200)
 const active=await result.json()
 assert.equal(active.role,'studio')
 assert.equal(active.accounts,undefined)
 console.log('Public HTTPS platform identity OK')
}
