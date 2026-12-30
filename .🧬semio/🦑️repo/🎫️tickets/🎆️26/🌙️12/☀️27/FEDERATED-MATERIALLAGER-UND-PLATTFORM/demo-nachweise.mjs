import {chromium} from 'playwright'
import {readFile} from 'node:fs/promises'
import {homedir} from 'node:os'
import {join,resolve} from 'node:path'

const output=resolve(process.argv[2])
const browser=await chromium.launch()
try{
 const page=await browser.newPage({locale:'de-DE',viewport:{width:1440,height:960}})
 await page.goto('http://127.0.0.1:4381')
 const access=(await readFile(join(homedir(),'.mit-bestand','studio','L0.key'),'utf8')).trim()
 await page.getByLabel('Zugangsschlüssel').fill(access)
 await page.getByRole('button',{name:'Anmelden'}).click()
 await page.locator('[data-a="detail"]').first().click()
 await page.getByText('Kennwert neu belegen',{exact:true}).click()
 await page.locator('[data-action="technical"]').scrollIntoViewIfNeeded()
 await page.evaluate(()=>document.fonts.ready)
 await page.screenshot({path:join(output,'materiallager-kennwert.png')})
 await page.goto('http://127.0.0.1:4380/?lang=de')
 await page.getByRole('button',{name:'Entwerfen',exact:true}).click()
 await page.locator('[data-a="edit"][data-id="sample01"]').click()
 await page.locator('[data-part]').filter({hasText:'Halle 04'}).first().click()
 await page.locator('[data-provenance] summary').click()
 await page.locator('[data-provenance]').scrollIntoViewIfNeeded()
 await page.locator('.model [role="status"]').waitFor({state:'hidden',timeout:15000})
 await page.evaluate(()=>document.fonts.ready)
 await page.screenshot({path:join(output,'plattform-nachweise.png')})
}finally{
 await browser.close()
}
