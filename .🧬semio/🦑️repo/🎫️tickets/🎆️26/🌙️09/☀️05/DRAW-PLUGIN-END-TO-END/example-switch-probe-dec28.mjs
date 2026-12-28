import { chromium } from 'playwright';
const browser = await chromium.launch({channel:'chrome', args:['--use-angle=swiftshader','--enable-unsafe-swiftshader','--enable-unsafe-webgpu']});
const page = await browser.newPage({locale:'en', viewport:{width:1440,height:900}});
page.on('pageerror', e => console.log('PAGEERROR',String(e)));
page.on('console', m => { if(m.type()==='error'||/refused|fault/i.test(m.text())) console.log('CONSOLE',m.type(),m.text().slice(0,1000)); });
try {
 for (const n of ['cold','reload']) { let t=Date.now(); await page.goto('http://127.0.0.1:6067',{waitUntil:'domcontentloaded',timeout:90000}); await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,null,{timeout:90000}); await page.locator('[data-surface-role="editor"] canvas').first().waitFor({state:'visible',timeout:90000}); console.log('NAV',n,Date.now()-t); }
 const picker=page.locator('[id="playground.navbar.fixture"]');
 const observe=()=>page.evaluate(()=>({time:Date.now(), picker:document.getElementById('playground.navbar.fixture')?.textContent, sequence:document.getElementById('playground.navbar.fixture')?.getAttribute('data-commit-sequence'), status:document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent, canvas:[...document.querySelectorAll('[data-surface-role="editor"] canvas')].map(c=>[c.width,c.height]), notices:[...document.querySelectorAll('[role="alert"],[role="status"]')].map(e=>e.textContent?.slice(0,300))}));
 console.log('BEFORE',JSON.stringify(await observe()));
 await picker.click(); await page.getByRole('option',{name:'Demo',exact:true}).click();
 const engagement=page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first(); const status=page.locator('[id="drawing-composite"] [data-slot="engagement-status"]'); if(!(await status.isVisible())) await engagement.click();
 for(let i=0;i<30;i++){const o=await observe(); console.log('POLL',i,JSON.stringify(o)); if(/\b[1-9]\d* layers?/.test(o.status||''))break; await page.waitForTimeout(1000);}
} finally { await browser.close(); }
