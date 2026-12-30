import {chromium} from 'playwright'
import {readFileSync} from 'node:fs'
import {homedir} from 'node:os'
import {join} from 'node:path'
import {demo,serve} from '../../../../../../../♻️mit-bestand/server.mjs'
const [out,base]=process.argv.slice(2),servers=[]
const configs=demo(17230),studio=configs.at(-1)
let address=base,token
if(!base){
 studio.demo=false
 for(const c of configs)servers.push(await serve(c))
 address='http://127.0.0.1:17230';token=Object.values(studio.accounts)[0]
}
const browser=await chromium.launch({args:['--enable-unsafe-swiftshader']})
try{
 const page=await browser.newPage({locale:'de-DE',viewport:{width:1440,height:900}})
 page.on('pageerror',e=>console.error('PAGE',e.message))
 page.on('console',m=>m.type()==='error'&&console.error('CONSOLE',m.text().slice(0,300)))
 const shot=async(name,wait=1200)=>{await page.waitForTimeout(wait);await page.screenshot({path:out+'/'+name+'.png'})}
 const tab=n=>page.locator('[data-a=tab][data-id="'+n+'"]').click()
 await page.goto(address)
 if(token){await page.fill('[name=token]',token);await page.click('form button[type=submit]')}
 await page.locator('article').first().waitFor()
 await shot('entdecken',12000)
 await page.locator('[data-a=map]').click();await shot('karte',3000);await page.locator('[data-a=map]').click()
 await page.locator('[data-a=detail]').nth(8).click();await shot('detail',2500)
 await page.locator('.inspector').evaluate(e=>e.scrollTo(0,750));await shot('detail-daten')
 await page.locator('[data-a=close]').click()
 await tab(1);await shot('kuratieren',2500)
 await tab(2);await shot('entwerfen',4000)
 if(base){
 await page.locator('[data-a=edit]').first().click();await shot('editor',3500)
 await page.click('[data-mode="3"]')
 await page.locator('[data-run=assessment]').click();await page.waitForSelector('[data-output=structure]');await shot('fem',2500)
 await page.click('[data-mode="4"]');await shot('energie')
 await page.click('[data-mode="1"]');await page.fill('[name=columns]','4');await page.fill('[name=rows]','3');await page.click('[data-run=collapse]');await page.getByText('WFC · 12').waitFor();await shot('wfc',3000)
 await page.click('[data-mode="2"]');await page.click('[data-run=nest]');await page.getByText(/Nest · 12 ✓|passen nicht|Keine Lösung|Rechenkern/).waitFor({timeout:40000});await shot('nest',2500)
 await page.locator('[data-a=close]').click()
 await page.setViewportSize({width:390,height:844});await tab(2);await shot('mobil-entwerfen',3000);await tab(0);await shot('mobil',3000)
 await page.setViewportSize({width:1440,height:900})
 await page.goto(base.replace('4380','4381'))
 await page.fill('[name=token]',readFileSync(join(homedir(),'.mit-bestand/studio/L0.key'),'utf8'));await page.click('form button[type=submit]')
 await page.locator('article').first().waitFor()
 await page.locator('[data-a=detail]').nth(0).click();await shot('lager-detail',3000);await page.locator('[data-a=close]').click()
 await page.locator('[data-a=record]').click();await page.waitForTimeout(2500)
 await page.locator('.inspector').evaluate(e=>e.scrollTo(0,900));await page.locator('[data-choice="Verteilung der Stückzahl"]').click();await page.click('[data-option=normal]')
 await page.getByText('Zeile').first().click();await shot('lager-erfassen',1500)
 }
}finally{await browser.close();servers.forEach(s=>s.close())}
