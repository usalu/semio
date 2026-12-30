import assert from 'node:assert/strict'
import {chromium} from 'playwright'
import {mkdir} from 'node:fs/promises'
import {join,resolve} from 'node:path'
import {pathToFileURL} from 'node:url'

const root=resolve(process.argv[2]),output=resolve(process.argv[3])
const {demo,serve}=await import(pathToFileURL(join(root,'server.mjs')))
await mkdir(output,{recursive:true})
const [config]=demo()
const warehouse=await serve({...config,port:0})
const url=server=>'http://127.0.0.1:'+server.address().port
const close=server=>new Promise((done,fail)=>server.close(error=>error?fail(error):done()))
const studioKey=crypto.randomUUID()
let studio,browser
try{
 studio=await serve({role:'studio',port:0,peers:[{id:config.site.id,url:url(warehouse),token:config.clients.Demo}],accounts:{'Mira Engel':studioKey}})
 async function platform(body){
  const response=await fetch(url(studio)+(body?'/api/command':'/api/state'),{
   method:body?'POST':'GET',headers:{Authorization:'Bearer '+studioKey,'Content-Type':'application/json'},
   body:body&&JSON.stringify({request:crypto.randomUUID(),...body})
  })
  assert.equal(response.status,200)
  return response.json()
 }
 const ref=config.site.id+'/B108'
 await platform({action:'design',name:'Altbau · Fensterlaibung',parts:[{ref,n:1,variant:{params:{casing:220}}}]})
 const [design]=(await platform()).designs
 await platform({action:'reserve',ref,n:1,design:design.key,revision:design.revision})
 const [job]=(await platform()).jobs
 assert.deepEqual(job.fit.exceeds,['z'])
 browser=await chromium.launch()
 async function capture(server,key,tab,name){
  const page=await browser.newPage({locale:'de-DE',viewport:{width:1440,height:960}})
  await page.goto(url(server))
  await page.getByLabel('Zugangsschlüssel').fill(key)
  await page.getByRole('button',{name:'Anmelden'}).click()
  await page.getByRole('button',{name:tab,exact:true}).click()
  const fit=page.locator('[data-order-fit]')
  await fit.getByText('Entwurfsmaß größer als Bestand',{exact:true}).waitFor()
  await fit.getByText('1.25 × 1.85 × 0.38 m',{exact:true}).waitFor()
  await fit.getByText('1.25 × 1.85 × 0.3 m',{exact:true}).waitFor()
  await page.evaluate(()=>document.fonts.ready)
  await page.waitForFunction(()=>{
   const card=document.querySelector('[data-slot="booking-stack"]')
   const submit=card?.querySelector('button[type="submit"]')
   return card&&(!submit||submit.getBoundingClientRect().bottom<=card.getBoundingClientRect().bottom)
  },null,{timeout:3000})
  await page.screenshot({path:join(output,name+'.png'),animations:'disabled'})
 }
 await capture(warehouse,config.accounts.Team,'Aufträge','materiallager-einbauauftrag')
 await capture(studio,studioKey,'Reservierungen','plattform-einbauauftrag')
}finally{
 await browser?.close()
 await Promise.all([warehouse,studio].filter(server=>server?.listening).map(close))
}
