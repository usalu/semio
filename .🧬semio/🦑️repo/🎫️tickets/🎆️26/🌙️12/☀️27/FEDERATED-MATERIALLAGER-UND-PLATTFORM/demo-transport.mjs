import {chromium} from 'playwright'
import {join,resolve} from 'node:path'

const browser=await chromium.launch()
try{
 const page=await browser.newPage({locale:'de-DE',viewport:{width:1440,height:960}})
 await page.goto('http://127.0.0.1:4380/?lang=de')
 await page.locator('[data-a="tab"][data-id="2"]').click()
 await page.locator('[data-a="edit"][data-id="sample00"]').click()
 await page.locator('[data-mode="2"]').click()
 await page.locator('[data-run="nest"]').click()
 await page.getByText('Transportansicht',{exact:true}).waitFor({timeout:45000})
 await page.locator('.model [role="status"]').waitFor({state:'hidden',timeout:15000})
 await page.evaluate(()=>document.fonts.ready)
 await page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done))))
 await page.screenshot({path:join(resolve(process.argv[2]),'plattform-transport.png')})
}finally{
 await browser.close()
}
