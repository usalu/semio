import {chromium} from 'playwright'
import {mkdir,readFile} from 'node:fs/promises'
import {homedir} from 'node:os'
import {join,resolve} from 'node:path'

const output=resolve(process.argv[2])
await mkdir(output,{recursive:true})
const browser=await chromium.launch()
try{
 const page=await browser.newPage({locale:'de-DE',viewport:{width:1440,height:960}})
 const capture=async(name,models)=>{
  await page.evaluate(()=>document.fonts.ready)
  await page.waitForFunction(selector=>{
   const visible=[...document.querySelectorAll(selector)].filter(element=>{
    const rect=element.getBoundingClientRect()
    return rect.width>0&&rect.height>0&&rect.bottom>0&&rect.top<innerHeight
   })
   return visible.length>0&&visible.every(element=>element.dataset.modelStatus==='ready')
  },models)
  await page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done))))
  await page.screenshot({path:join(output,name+'.png'),animations:'disabled'})
 }
 const captureSection=async(title,axis,name)=>{
  await page.getByRole('button',{name:title,exact:true}).click()
  await page.getByRole('dialog').getByRole('combobox',{name:'Schnitt',exact:true}).click()
  await page.getByRole('option',{name:new RegExp('^'+axis.toUpperCase()+' · ')}).click()
  await page.getByRole('dialog').getByText(/^Schnitt · /).waitFor()
  await page.waitForFunction(()=>{
   const toolbar=document.querySelector('[role="dialog"] .view-buttons')
   const readout=toolbar?.querySelector('[aria-hidden="true"].mono')
   if(!readout)return false
   const a=toolbar.getBoundingClientRect(),b=readout.getBoundingClientRect()
   return b.width>0&&b.top>=a.top&&b.bottom<=a.bottom&&b.right<=a.right
  })
  await capture(name,'[role="dialog"] .model')
  await page.getByRole('button',{name:'Schließen',exact:true}).click()
 }
 await page.goto('http://127.0.0.1:4381')
 const team=(await readFile(join(homedir(),'.mit-bestand','studio','L0.key'),'utf8')).trim()
 await page.getByLabel('Zugangsschlüssel').fill(team)
 await page.getByRole('button',{name:'Anmelden'}).click()
 await page.locator('article canvas').first().waitFor()
 if(process.argv.includes('--typologies')){
  await page.getByRole('heading',{name:'Spannbeton-Hohlplatte · Logistikhalle',exact:true}).scrollIntoViewIfNeeded()
 }
 await capture('materiallager','article .model')
 if(process.argv.includes('--interior')){
  await page.getByRole('button',{name:'Doppelbodenmodul · Bürohaus am Kanal',exact:true}).click()
  await capture('materiallager-doppelboden','[role="dialog"] .model')
  await page.getByRole('button',{name:'Schließen',exact:true}).click()
 }
 if(process.argv.includes('--section'))await captureSection('Spannbeton-Hohlplatte · Logistikhalle','x','materiallager-schnitt')
 if(process.argv.includes('--box-window')){
  await page.getByRole('button',{name:'Fenster · Altbau Moabit',exact:true}).click()
  await capture('materiallager-kastenfenster','[role="dialog"] .model')
 }
 await page.goto('http://127.0.0.1:4380')
 if(process.argv.includes('--interior')){
  for(const [title,name] of [['Akustikdeckenkassette · Medienhaus','akustikdecke'],['Demontierbare Glastrennwand · Verwaltungsbau','glastrennwand']]){
   await page.getByRole('button',{name:title,exact:true}).click()
   await capture('plattform-'+name,'[role="dialog"] .model')
   await page.getByRole('button',{name:'Schließen',exact:true}).click()
  }
 }
 if(process.argv.includes('--depth')){
  await page.locator('.discovery-filters summary').click()
  await page.locator('[name="q"]').fill('Altbau Moabit')
  await page.locator('[name="maxDepth"]').fill('0.30')
  await page.locator('article').getByText('1.25 × 1.85 × 0.3 m',{exact:true}).waitFor()
  await capture('plattform-einbautiefe','article .model')
  await page.locator('[name="maxDepth"]').fill('')
  await page.locator('[name="q"]').fill('')
 }
 if(process.argv.includes('--section'))await captureSection('Beton-Sandwichfassadenplatte · Berufsschule','z','plattform-schnitt')
 if(process.argv.includes('--box-window')){
  await page.getByRole('button',{name:'Fenster · Altbau Moabit',exact:true}).click()
  await capture('plattform-kastenfenster','[role="dialog"] .model')
  await page.getByRole('button',{name:'Schließen',exact:true}).click()
 }
 if(process.argv.includes('--typologies')){
  const facade=page.getByRole('button',{name:'Beton-Sandwichfassadenplatte · Berufsschule',exact:true})
  await facade.click()
  await capture('plattform-typologien','[role="dialog"] .model')
  await page.getByRole('button',{name:'Schließen',exact:true}).click()
  await page.evaluate(()=>window.scrollTo(0,0))
 }
 if(process.argv.includes('--collections')){
  await page.getByRole('button',{name:'Kuratieren',exact:true}).click()
  await page.getByRole('button',{name:'Umbenennen',exact:true}).first().waitFor()
  await capture('plattform-kollektionen','article .model')
 }
 if(process.argv.includes('--search')){
  await page.locator('.discovery-filters summary').click()
  await page.locator('[name="q"]').fill('Fenster')
  await page.locator('[name="pieces"]').fill('4')
  await page.locator('[name="price"]').fill('140')
  await page.locator('[data-choice="sort"]').click()
  await page.locator('[data-option="price"]').click()
  await capture('plattform-bauteilsuche','article .model')
  await page.locator('[name="q"]').fill('')
  await page.getByRole('button',{name:'Weitere Filter zurücksetzen'}).click()
 }
 if(process.argv.includes('--offline-map'))await page.route('https://tile.openstreetmap.org/**',route=>route.abort())
 if(process.argv.includes('--map')){
  await page.getByRole('button',{name:'Karte',exact:true}).click()
  await page.locator('[data-choice="Ebene"]').click()
  await page.locator('[data-option="parts"]').click()
  await page.getByLabel('Standort am',{exact:true}).fill('2027-06-01')
  await page.locator('[data-a="location"]').filter({hasText:'Depot Spandau'}).click()
  const offline=process.argv.includes('--offline-map')
  if(offline)await page.locator('[data-map-grid]').waitFor()
  await capture(offline?'plattform-karte-gradnetz':'plattform-karte','article .model')
 }
 await page.getByRole('button',{name:'Entwerfen',exact:true}).click()
 await page.locator('.designs canvas').first().waitFor()
 await page.getByText('Graue Emissionen',{exact:false}).first().waitFor()
 await capture('plattform','.designs .model')
 if(process.argv.includes('--wfc')){
  await page.locator('[data-a="edit"][data-id="sample01"]').click()
  await page.locator('[data-mode="1"]').click()
  await page.locator('input[name="columns"]').fill('2')
  await page.locator('input[name="rows"]').fill('1')
  await page.getByLabel('Passende Ports verbinden').check()
  await page.getByRole('button',{name:'Auswahl fixieren',exact:true}).click()
  await page.locator('[data-run="collapse"]').click()
  await page.getByText('WFC-Vorschau',{exact:true}).waitFor()
  await page.locator('[data-wfc-rule="pins"]').waitFor()
  await capture('plattform-wfc','.stage .model')
  if(process.argv.includes('--wfc-conflict')){
   await page.getByRole('button',{name:'Verwerfen',exact:true}).click()
   await page.locator('input[name="pin"]').fill('2')
   await page.getByRole('button',{name:'Auswahl fixieren',exact:true}).click()
   await page.getByLabel('Unterschiedliche Nachbarn').check()
   await page.getByText('Fixierte Nachbarn widersprechen sich',{exact:false}).waitFor()
   await capture('plattform-wfc-konflikt','.stage .model')
  }
  await page.getByRole('button',{name:'Schließen',exact:true}).click()
 }
 if(process.argv.includes('--assessment')){
  await page.locator('[data-a="assessment-history"][data-id="sample01"]').click()
  await page.getByRole('dialog').getByText('Revision 1',{exact:false}).first().waitFor()
  await page.screenshot({path:join(output,'plattform-pruefverlauf.png'),animations:'disabled'})
 }
}finally{await browser.close()}
