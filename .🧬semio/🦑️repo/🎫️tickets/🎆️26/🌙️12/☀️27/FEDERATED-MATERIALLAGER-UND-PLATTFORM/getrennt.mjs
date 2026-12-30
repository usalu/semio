import {spawn} from 'node:child_process'
import {writeFileSync,mkdirSync} from 'node:fs'
import {resolve} from 'node:path'
import {pathToFileURL} from 'node:url'
import assert from 'node:assert/strict'
const root=resolve(process.argv[2]),dir=resolve(process.argv[3])
mkdirSync(dir,{recursive:true})
const {deployment}=await import(pathToFileURL(resolve(root,'betrieb/deploy.mjs')))
const {files}=deployment({packageRoot:root,stockHost:'lager.example.org'})
const stock=JSON.parse(files['private/warehouse.json'])
const base=JSON.parse(files['private/studio.json'])[0]
const key=()=>crypto.randomUUID()+crypto.randomUUID(),tb=key(),jan=key()
const {Team:team}=stock[0].accounts,{Atelier:mira}=base.accounts
Object.assign(stock[0],{host:'127.0.0.1',port:4481})
stock[0].clients.B=tb
const plan=(port,token,user)=>[{...base,host:'127.0.0.1',port,peers:[{...base.peers[0],url:'http://127.0.0.1:4481',token}],accounts:{Atelier:user}}]
const procs=[]
const start=async(name,config)=>{
 const file=dir+'/'+name+'.json';writeFileSync(file,JSON.stringify(config),{mode:0o600})
 procs.push(spawn(process.execPath,[root+'/server.mjs',file],{cwd:dir,env:{...process.env,MB_DATA:dir+'/'+name,MB_ENGINE:''},stdio:['ignore','ignore','inherit']}))
 for(let i=0;i<60;i++){try{await fetch('http://127.0.0.1:'+config[0].port+'/api/info');return}catch{await new Promise(r=>setTimeout(r,250))}}
 throw Error(name)
}
const api=async(port,token,path,body)=>{
 const r=await fetch('http://127.0.0.1:'+port+'/api/'+path,{method:body?'POST':'GET',headers:{Authorization:'Bearer '+token,'Content-Type':'application/json'},body:body&&JSON.stringify(body)})
 return [r.status,await r.json()]
}
const cmd=(port,token,body)=>api(port,token,'command',{request:crypto.randomUUID(),...body})
try{
 await start('lager',stock);await start('plattform-a',plan(4480,base.peers[0].token,mira));await start('plattform-b',plan(4490,tb,jan))
 const type=(await (await fetch('http://127.0.0.1:4481/api/info')).json()).types[4]
 const {services,de,en,...item}=type
 assert.equal((await cmd(4481,team,{action:'record',item:{...item,type:4,name:'Träger',quantity:3,tolerance:.02,crossTolerance:{y:.01},evidence:'gesichert',source:'Aufmaß',installed:true,from:'2027-05-02',until:'2028-12-31',locations:[{place:'Hof',lat:52.5,lon:13.4}],distribution:{family:'normal',property:'x',mean:5,sd:.02,marginals:[{family:'uniform',property:'y',min:item.y-.01,max:item.y+.01}]},facts:{}}}))[0],200)
 const id=Object.keys((await api(4481,team,'state'))[1].items)[0]
 await cmd(4481,team,{action:'capacity',id,service:services[0].key,enabled:true,capacity:2,eur:35});await cmd(4481,team,{action:'offer',id,offered:true})
 const a=(await api(4480,mira,'state'))[1].items,b=(await api(4490,jan,'state'))[1].items
 assert.equal(a.length,1);assert.equal(b[0].name,'Träger')
 const ref=stock[0].site.id+'/'+id,want={action:'reserve',ref,n:2,services:[services[0].key]}
 const both=await Promise.all([cmd(4480,mira,want),cmd(4490,jan,want)])
 assert.deepEqual(both.map(r=>r[0]).sort(),[200,409])
 assert.equal((await cmd(4480,mira,{action:'message',ref,note:'Sind Prüfunterlagen verfügbar?',contact:'Atelier'}))[0],200)
 const [thread]=(await api(4481,team,'state'))[1].messages
 assert.equal((await cmd(4481,team,{action:'reply',thread:thread.uid,note:'Ja, der Prüfbericht liegt vor.'}))[0],200)
 assert.equal((await api(4480,mira,'state'))[1].messages[0].replies[0].note,'Ja, der Prüfbericht liegt vor.')
 assert.equal((await api(4490,jan,'state'))[1].messages.length,0)
 assert.equal((await cmd(4480,mira,{action:'design',name:'Test',frame:true,area:20,parts:[{ref,n:1,variant:{y:item.y-.004}}],evaluate:true,neededOn:'2027-06-01'}))[0],200)
 const saved=(await api(4480,mira,'state'))[1].designs[0],d=saved.result
 assert(d.primary>0&&d.frame.parts[0].ratio>0)
 assert.deepEqual(d.cutReview,[{index:0,dimensions:['y']}])
 const doc={name:'Aufmaß.pdf',kind:'report',created:'2026-03-04',modified:'2026-03-05',people:['Atelier'],data:'JVBERi0='}
 assert.equal((await cmd(4481,team,{action:'attach',id,doc:{...doc,modified:true}}))[0],400)
 assert.equal((await cmd(4481,team,{action:'attach',id,doc}))[0],200)
 const measured={action:'measure',id,revision:0,tolerance:.02,crossTolerance:{y:.008},distribution:null,fact:{source:'Nachmessung',evidence:'gesichert',document:0,place:'Seite 1'}}
 assert.equal((await cmd(4481,team,measured))[0],200)
 assert.equal((await cmd(4481,team,measured))[0],409)
 for(const [port,token] of [[4480,mira],[4490,jan]]){
  const [next]=(await api(port,token,'state'))[1].items
  assert.equal(next.measurementRevision,1)
  assert.equal(next.measurementFacts.y.document,0)
  assert.equal(next.crossTolerance.y,.008)
  assert.deepEqual(await api(port,token,'file/'+ref+'/0'),[200,doc])
 }
 assert.equal((await api(4480,mira,'state'))[1].designs[0].parts[0].item.stock.crossTolerance.y,.01)
 assert.equal((await cmd(4480,mira,{action:'reserve',ref,n:1,design:saved.key,revision:saved.revision}))[0],200)
 const booking=(await api(4480,mira,'state'))[1].jobs.find(j=>j.design===saved.key)
 assert.equal(booking.ref,ref)
 assert.equal(booking.pickupOn,'2027-06-01')
 assert.equal((await cmd(4480,mira,{action:'release',key:booking.key}))[0],200)
 const step=await fetch('http://127.0.0.1:4480/api/geometry',{method:'POST',headers:{Authorization:'Bearer '+mira,'Content-Type':'application/json'},body:JSON.stringify({item:a[0],format:'step'})})
 assert((await step.text()).startsWith('ISO-10303-21'))
 const [status,packed]=await api(4480,mira,'solve',{command:'nest',parts:[a[0]],stock:[5.05,.17,.31]})
 assert.equal(status,200)
 assert.equal(packed.placements.length,1)
 assert.equal((await (await fetch('http://127.0.0.1:4480/theme.css')).text()).includes('Anta'),true)
 console.log('Paket getrennt: 1 Lager, 2 Plattformen, Nachmessung, Dokumente, Buchungskonflikt, Entwurf, FEM, Energie, STEP OK')
}finally{procs.forEach(p=>p.kill())}
