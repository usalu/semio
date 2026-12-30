import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";
const browser = await launchAcceptanceBrowserV1();
const context = await browser.newContext({locale:"en-GB",viewport:{width:1440,height:900}});
try {
  const page = await context.newPage();
  await page.addInitScript((defer) => {
    const Native = window.ResizeObserver; let serial=0;
    const callbacks: any[] = [], errors: any[] = [];
    (window as any).__resizeProbe = {callbacks, errors};
    window.ResizeObserver = class extends Native {
      constructor(callback: ResizeObserverCallback) {
        const id=++serial, stack=new Error().stack?.split("\n").slice(0,2).join(" ");
        super((entries, observer) => {
          callbacks.push({id, time: performance.now(), stack, entries: entries.map(entry => ({tag:entry.target.tagName, className:entry.target.className, role:entry.target.getAttribute("role"), window:entry.target.closest("[data-surface-window-kind-id]")?.getAttribute("data-surface-window-kind-id"), width:entry.contentRect.width,height:entry.contentRect.height}))});
          if(callbacks.length>200) callbacks.shift();
          if (defer && (defer === "all" || defer.split(",").some(frame => stack?.includes(":" + frame)))) requestAnimationFrame(() => callback(entries,observer));
          else callback(entries,observer);
        });
      }
    };
    window.addEventListener("error", event => {if(event.message.includes("ResizeObserver")) errors.push({time:performance.now(),message:event.message, callbacks:callbacks.filter(entry => performance.now() - entry.time < 30).map(entry => ({stack:entry.stack, entries:entry.entries.map((item:any) => item.className)}))});});
  }, process.env.PROBE_DEFER ?? "");
  await page.goto("http://127.0.0.1:6042/?example=demo",{waitUntil:"domcontentloaded",timeout:20000});
  const shell=page.locator("[data-shell-id][data-shell-ready]").first(); await shell.waitFor({timeout:60000});
  const register=shell.locator('[data-surface-window-kind-id="architect-register"]');
  const room=register.getByRole("button",{name:"Reception",exact:true});await room.waitFor({timeout:40000});
  console.log("initial",JSON.stringify(await page.evaluate(()=>(window as any).__resizeProbe.errors)));
  const before=shell.getByText("Reception ↔ Waiting [Required]",{exact:true}).or(shell.getByText("Waiting ↔ Reception [Required]",{exact:true}));
  await before.click({timeout:15000}); console.log("after relationship",JSON.stringify(await page.evaluate(()=>(window as any).__resizeProbe.errors))); await room.focus(); await room.press("F2");
  const input=register.locator('input').filter({hasNot:page.locator('[type="hidden"]')}).first();await input.fill("Reception desk");await input.press("Enter");
  await register.getByRole("button",{name:"Reception desk",exact:true}).waitFor({timeout:20000});
  await shell.locator('[data-semio-browser-documents="saved"]').waitFor({timeout:20000});
  console.log("after edits",JSON.stringify(await page.evaluate(()=>(window as any).__resizeProbe.errors)));

} finally { await context.close(); await browser.close(); }
