import assert from 'node:assert/strict'
import {resolve} from 'node:path'
import {pathToFileURL} from 'node:url'

const root=resolve(process.argv[2])
const {demo,serve}=await import(pathToFileURL(resolve(root,'server.mjs')))
const config=demo()[0],servers=[]
const key=()=>crypto.randomUUID()+crypto.randomUUID()
config.clients.Second=key()
const start=async c=>{
 const service=await serve({...c,port:0})
 servers.push(service)
 return 'http://127.0.0.1:'+service.address().port
}
const request=async(base,token,path,command)=>{
 const headers={Authorization:'Bearer '+token,'Content-Type':'application/json'}
 const response=await fetch(base+'/api/'+path,{headers,method:command?'POST':'GET',body:command&&JSON.stringify({...command,request:crypto.randomUUID()}),signal:AbortSignal.timeout(6000)})
 return [response.status,await response.json()]
}
try{
 const warehouse=await start(config)
 const [status,state]=await request(warehouse,config.accounts.Team,'state')
 assert.equal(status,200)
 const [item]=Object.values(state.items),ref=config.site.id+'/'+item.id
 const doc={name:'Messbericht.pdf',kind:'report',created:'2026-03-04',modified:'2026-03-05',people:['Atelier'],data:'JVBERi0='}
 const attach={action:'attach',id:item.id,doc}
 assert.equal((await request(warehouse,config.accounts.Team,'command',{...attach,doc:{...doc,modified:true}}))[0],400)
 assert.equal((await request(warehouse,config.accounts.Team,'command',attach))[0],200)
 const index=item.documents.length
 const measure={action:'measure',id:item.id,revision:0,tolerance:item.tolerance,crossTolerance:{y:.008},distribution:item.distribution||null,fact:{source:'Nachmessung',evidence:'gesichert',document:index,place:'Seite 1'}}
 assert.equal((await request(warehouse,config.accounts.Team,'command',measure))[0],200)
 assert.equal((await request(warehouse,config.accounts.Team,'command',measure))[0],409)
 for(const token of Object.values(config.clients)){
  const user=key(),studio=await start({role:'studio',peers:[{id:config.site.id,url:warehouse,token}],accounts:{Atelier:user}})
  const info=await fetch(studio+'/api/info').then(r=>r.json())
  assert(info.contract.stock.includes('measure')&&info.contract.document.required.includes('modified'))
  const [status,state]=await request(studio,user,'state')
  assert.equal(status,200)
  const next=state.items.find(i=>i.ref===ref)
  assert.equal(next.measurementRevision,1)
  assert.equal(next.crossTolerance.y,.008)
  assert.equal(next.measurementFacts.y.document,index)
  assert.equal(next.documents[index].data,undefined)
  assert.deepEqual(await request(studio,user,'file/'+ref+'/'+index),[200,doc])
 }
 console.log('Paket-API: Lager, 2 Plattformen, Nachmessung, Revision und validierter Dokumentabruf OK')
}finally{
 await Promise.all(servers.map(server=>new Promise((done,fail)=>server.close(error=>error?fail(error):done()))))
}
