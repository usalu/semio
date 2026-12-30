import {chromium} from 'playwright'
import {fileURLToPath} from 'node:url'
import {demo,serve} from '../../../../../../../♻️mit-bestand/server.mjs'
const servers=[]
const browser=await chromium.launch()
try{
 const configs=demo(16250)
 for(const c of configs)servers.push(await serve(c))
 const page=await browser.newPage({locale:'de-DE',viewport:{width:1180,height:760}})
 page.on('pageerror',e=>console.log(e.message))
 page.on('console',m=>{if(m.type()==='error')console.log(m.text().slice(0,200))})
 page.setDefaultTimeout(5000)
 await page.goto('http://127.0.0.1:16250')
 const snap=async name=>{
 await page.evaluate(()=>document.fonts.ready)
 await page.screenshot({path:fileURLToPath(new URL('🗑️generated/'+name+'.png',import.meta.url))})
 }
 await snap('catalog')
 await page.locator('[data-a="detail"]').first().click()
 await snap('detail')
 await page.keyboard.press('Escape')
 await page.locator('[data-a="tab"][data-id="2"]').click()
 await snap('design')
 await page.locator('[data-a="theme"]').click()
 await page.setViewportSize({width:390,height:844})
 await page.waitForFunction(()=>document.documentElement.dataset.uiDevice==='mobile')
 await page.evaluate(()=>Promise.all(document.getAnimations().filter(a=>a.effect.getTiming().iterations===1).map(a=>a.finished.catch(()=>{}))))
 await snap('mobile')
 console.log(await page.evaluate(()=>['html','body','main','[data-a=new]','[data-a=tab]','[data-a=tab] svg'].map(s=>{
 const style=getComputedStyle(document.querySelector(s))
 return [s,style.color,style.backgroundColor,style.getPropertyValue('--foreground'),style.getPropertyValue('--muted-foreground'),style.opacity]
 })))
}finally{await browser.close();servers.forEach(s=>s.close())}
