import assert from 'node:assert/strict'
import {readFile} from 'node:fs/promises'
import {homedir} from 'node:os'
import {join,resolve} from 'node:path'

const studio='http://127.0.0.1:4380',stock='http://127.0.0.1:4381'
const requestId='demo-abholbereit-altbau-moabit',component='L0/B108'
const preparation='Demobeispiel · Das Fenster wird für den Transport vorbereitet.'
const pickup='Demobeispiel · Abholung an Tor 2.'
const meta=await fetch(studio+'/api/info').then(response=>response.json())
const designer=meta.accounts?.['Mira Engel']
assert(designer&&meta.contract.order.action==='fulfil')
const team=(await readFile(join(homedir(),'.mit-bestand','studio','L0.key'),'utf8')).trim()
async function api(base,token,path,command){
 const response=await fetch(base+'/api/'+path,{method:command?'POST':'GET',headers:{Authorization:'Bearer '+token,'Content-Type':'application/json'},body:command&&JSON.stringify(command),signal:AbortSignal.timeout(6000)})
 assert.equal(response.status,200)
 return response.json()
}
async function find(){
 const {jobs,closedOrders}=await api(studio,designer,'bookings')
 return [...jobs,...closedOrders].find(order=>order.request===requestId)
}
let order=await find()
if(!order){
 const {items}=await api(studio,designer,'state')
 const item=items.find(item=>item.ref===component)
 assert(item&&!item.installed&&item.available)
 await api(studio,designer,'command',{action:'reserve',ref:component,n:1,pickupOn:item.from||undefined,request:requestId})
 order=await find()
}
for(const [before,stage,note] of [['reserved','preparing',preparation],['preparing','ready',pickup]]){
 if(order.stage!==before)continue
 await api(stock,team,'command',{action:'fulfil',request:requestId+'-'+stage,key:order.key,revision:order.revision,stage,note})
 order=await find()
}
assert.equal(order.stage,'ready')
assert.equal(order.timeline.at(-1).note,pickup)
console.log('Demo-Auftrag Altbau Moabit · abholbereit')
if(process.argv[2]){
 const {chromium}=await import('playwright')
 const browser=await chromium.launch()
 const output=resolve(process.argv[2])
 try{
  const page=await browser.newPage({locale:'de-DE',viewport:{width:1440,height:960}})
  await page.goto(stock)
  await page.getByLabel('Zugangsschlüssel').fill(team)
  await page.getByRole('button',{name:'Anmelden'}).click()
  await page.getByRole('button',{name:'Aufträge',exact:true}).click()
  await page.getByText(pickup,{exact:true}).waitFor()
  await page.locator('[data-order-stage="ready"]').filter({hasText:pickup}).getByText('Auftragsverlauf',{exact:true}).click()
  await page.evaluate(()=>document.fonts.ready)
  await page.screenshot({path:join(output,'materiallager-auftrag.png')})
  await page.goto(studio)
  await page.getByRole('button',{name:'Reservierungen',exact:true}).click()
  await page.getByText(pickup,{exact:true}).waitFor()
  await page.locator('[data-order-stage="ready"]').filter({hasText:pickup}).getByText('Auftragsverlauf',{exact:true}).click()
  await page.evaluate(()=>document.fonts.ready)
  await page.screenshot({path:join(output,'plattform-auftrag.png')})
 }finally{await browser.close()}
}
