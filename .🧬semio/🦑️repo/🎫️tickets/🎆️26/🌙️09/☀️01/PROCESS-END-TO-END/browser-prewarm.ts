import { chromium } from 'playwright';
const browser=await chromium.launch({channel:'chrome',headless:true});
try {const page=await browser.newPage();await page.goto('http://127.0.0.1:6022/?example=demo&role=editor',{waitUntil:'domcontentloaded',timeout:90000});await page.waitForTimeout(20000);console.log('Vite prewarm navigation completed');} finally {await browser.close();}
