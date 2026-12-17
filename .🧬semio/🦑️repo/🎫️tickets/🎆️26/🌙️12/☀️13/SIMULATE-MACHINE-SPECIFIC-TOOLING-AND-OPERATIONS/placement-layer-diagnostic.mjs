import { chromium } from "playwright";
const browser=await chromium.launch({channel:"chrome",headless:true}),page=await browser.newPage({viewport:{width:1440,height:900}});
try {
 await page.goto("http://127.0.0.1:6022/?example=demo&role=editor");
 await page.getByRole("button",{name:"Workshop",exact:true}).waitFor({timeout:30000});
 await page.getByText("No example",{exact:true}).first().waitFor({state:"hidden",timeout:180000});
 await page.getByRole("button",{name:"Workshop",exact:true}).click();
 await page.getByText("CNC Router — Pocket",{exact:true}).first().waitFor({timeout:30000});
 const state=async()=>await page.evaluate(()=>({body:document.body.innerText.slice(0,2000),stack:document.elementsFromPoint(720,450).slice(0,8).map(e=>({html:e.outerHTML.slice(0,500),style:getComputedStyle(e).cssText,pointer:getComputedStyle(e).pointerEvents,role:e.getAttribute("role"),label:e.getAttribute("aria-label")}))}));
 console.log("OPEN",JSON.stringify(await state()));
 await page.keyboard.press("Escape");await page.mouse.click(720,450,{button:"right"});await page.waitForTimeout(1000);console.log("CONTEXT",JSON.stringify(await state()));await page.screenshot({path:".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/🗑️generated/placement-context.png"});
}finally{await browser.close()}
