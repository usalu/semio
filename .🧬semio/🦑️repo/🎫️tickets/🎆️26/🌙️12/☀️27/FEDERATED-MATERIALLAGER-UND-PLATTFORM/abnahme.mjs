import {chromium} from 'playwright'
import {readFileSync} from 'node:fs'
import {homedir} from 'node:os'
import {join} from 'node:path'
import assert from 'node:assert/strict'
const browser=await chromium.launch()
try{
 const page=await browser.newPage({locale:'de-DE'})
 page.setDefaultTimeout(7500)
 for(let i=0;i<4;i++){
 await page.goto('http://127.0.0.1:'+(4380+i))
 if(i){
 await page.fill('input[name=token]',readFileSync(join(homedir(),'.mit-bestand','studio','L'+(i-1)+'.key'),'utf8'))
 await page.click('form button[type=submit]')
 }
 await page.waitForSelector('article canvas')
 assert.equal(await page.locator('article').count(),i?12:36)
 if(i===1){
 await page.locator('[data-a="detail"]').first().click()
 await page.locator('form[data-action="availability"] input[name="from"]').waitFor()
 await page.getByText('Maßband neu erfassen',{exact:true}).click()
 await page.locator('form[data-action="measure"] input[name="source"]').waitFor()
 await page.locator('form[data-action="attach"]').getByLabel('Bearbeitet am',{exact:false}).waitFor()
 await page.click('[data-a="close"]')
 await page.click('[data-a="record"]')
 await page.locator('input[name="tolerance-y"]').waitFor()
 await page.locator('[data-choice="Höhe"]').waitFor()
 await page.click('[data-a="close"]')
 }
 if(!i){
 const result=await page.evaluate(async()=>{
 const info=await fetch('/api/info').then(r=>r.json())
 const headers={Authorization:'Bearer '+Object.values(info.accounts)[0],'Content-Type':'application/json'}
 const {items}=await fetch('/api/state',{headers}).then(r=>r.json())
 const part=items.find(i=>i.type===5)
 const body={command:'nest',parts:[part],stock:[part.x+.02,part.z+.02,part.y+.02]}
 const response=await fetch('/api/solve',{method:'POST',headers,body:JSON.stringify(body)})
 return response.ok?(await response.json()).placements.length:0
 })
 assert.equal(result,1)
 await page.click('[data-a=tab][data-id="2"]')
 await page.getByText('Standsicherheit (GZT)',{exact:false}).first().waitFor()
 await page.getByText('Graue Emissionen',{exact:false}).first().waitFor()
 await page.locator('[data-a="takeoff"]').first().click()
 await page.locator('.takeoff tbody tr').first().waitFor()
 await page.click('[data-a="close"]')
 await page.click('[data-a=tab][data-id="4"]')
 await page.getByRole('main').waitFor()
 }
 console.log(4380+i,'OK')
 }
}finally{await browser.close()}
