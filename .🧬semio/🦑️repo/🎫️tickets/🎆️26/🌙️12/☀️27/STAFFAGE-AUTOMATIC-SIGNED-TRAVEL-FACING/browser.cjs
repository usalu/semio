const { chromium, webkit } = require('playwright');
const assert = require('node:assert/strict');
const origin = process.argv[2] || process.env.STAFFAGE_PROBE_ORIGIN || 'http://127.0.0.1:18801';
(async () => {
  for (const [engine, options] of [[chromium,{channel:'chrome'}],[webkit,{}]]) {
    if (process.env.STAFFAGE_ONLY_WEBKIT && engine.name() !== 'webkit') continue;
    const browser = await engine.launch({headless:true,...options});
    try {
      for (const asset of ['volleyball-player','beach-volleyball-player']) for (const width of [390,1440]) {
        if (process.env.STAFFAGE_ONLY_WEBKIT && (asset !== 'beach-volleyball-player' || width !== 1440)) continue;
        const page = await browser.newPage({viewport:{width,height:900},hasTouch:width===390});
        try {
          await page.goto(`${origin}/#/playground/plan?p=${asset}~3`);
          await page.getByRole('button',{name:'Use the linked composition'}).click();
          const actor = page.locator('[data-placement="url-0"]:visible').first();
          await actor.click();
          await page.getByLabel('Pose or clip',{exact:true}).selectOption('clip:backpedal');
          await page.getByRole('button',{name:'Add waypoint'}).click();
          if (process.env.STAFFAGE_PREFLIGHT) { console.log(`${engine.name()} ${width} ${asset}: clip and waypoint controls available`); continue; }
          const facing = page.getByLabel('Travel facing',{exact:true});
          assert.equal(await facing.inputValue(), 'automatic');
          const warning = page.getByText('Clip motion is unknown or opposite to the selected facing at', {exact:false});
          assert.equal(await warning.count(), 0);
          await facing.selectOption('forward');
          await warning.waitFor();
          await facing.selectOption('backward');
          await warning.waitFor({state:'hidden'});
          await facing.selectOption('automatic');
          assert.equal(await facing.inputValue(), 'automatic');
          await page.getByLabel('Automatic travel time',{exact:true}).check();
          await page.getByLabel('Travel speed',{exact:true}).fill(asset==='volleyball-player'?'2':'1.5');
          const marker = page.locator('[data-viewpoint="plan"] [data-plan-turn]').first();
          await page.waitForFunction(() => { const e=document.querySelector('[data-viewpoint="plan"] [data-plan-turn]'); return e && Math.abs(Math.abs(Number(e.getAttribute('data-yaw-deg')))-180)<1; });
          const pause = page.getByRole('button',{name:'Pause',exact:true});
          if (await pause.count()) await pause.first().click();
          const scrub=page.getByLabel('Time',{exact:true}).last();
          await scrub.fill('0');
          await page.waitForFunction(()=>[...document.querySelectorAll('[data-placement="url-0"]')].some(e=>e.getClientRects().length && Math.abs(Number(e.getAttribute('data-x-m'))-3)<0.02));
          const before=Number(await actor.getAttribute('data-x-m'));
          await scrub.fill('0.3');
          if (process.env.STAFFAGE_DEBUG) { await page.waitForTimeout(1000); console.log({before, range:await scrub.inputValue(), actors:await page.locator('[data-placement="url-0"]').evaluateAll(es=>es.map(e=>({x:e.getAttribute('data-x-m'),rect:e.getClientRects().length}))) }); }
          await page.waitForFunction(x=>[...document.querySelectorAll('[data-placement="url-0"]')].some(e=>e.getClientRects().length && Number(e.getAttribute('data-x-m'))>x+0.1),before);
          assert(Math.abs(Math.abs(Number(await marker.getAttribute('data-yaw-deg')))-180)<1);
          console.log(`${engine.name()} ${width} ${asset}: automatic backward facing, overrides and positive progress`);
        } finally { await page.close(); }
      }
    } finally { await browser.close(); }
  }
})().catch(error=>{console.error(error);process.exitCode=1});
