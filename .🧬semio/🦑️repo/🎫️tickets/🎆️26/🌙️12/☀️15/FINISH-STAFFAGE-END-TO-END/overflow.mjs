import {chromium} from "playwright";
const browser=await chromium.launch({channel:'chrome'});
try{
const page=await browser.newPage({viewport:{width:390,height:844},locale:'en-US'});
await page.goto((process.argv[2]??'http://127.0.0.1:6073/')+'#/playground/plan');
await page.waitForSelector('[data-stage=plan]');
await page.waitForTimeout(500);
for(const open of [false,true]){
 if(open)await page.locator('summary').filter({hasText:'Scene settings'}).first().click();
 await page.waitForTimeout(300);
 console.log(await page.evaluate(()=>[...document.querySelectorAll('[data-page=playground], [data-page=playground] *')].filter(n=>n instanceof HTMLElement && n.clientWidth>0 && !n.closest('[data-stage],svg') && (n.clientWidth<n.scrollWidth-1||n.getBoundingClientRect().right>391||n.classList.contains('staffage-results-tools')||n.matches('[data-staffage-scroll]'))).slice(0,20).map(n=>[n.tagName,n.dataset.slot||'',n.clientWidth,n.scrollWidth,n.clientHeight,n.scrollHeight,n.className.slice(0,90)].join(' ')).join('\n')));
}
}finally{await browser.close()}
