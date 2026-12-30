const { chromium, webkit } = require('/Users/ueli/Documents/semio/node_modules/playwright');
const assert = require('node:assert/strict');
const origin = process.argv[2] || 'http://127.0.0.1:18820';
const selected = process.argv[3] || 'chromium';
(async () => {
  const engine = selected === 'webkit' ? webkit : chromium;
  const browser = await engine.launch(selected === 'webkit' ? {headless:true} : {channel:'chrome',headless:true});
  const context = await browser.newContext({viewport:{width:390,height:844},locale:'en-US'});
  await context.addInitScript(() => { Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{window.__copied=text;}}}); });
  let page = await context.newPage(); page.setDefaultTimeout(20000);
  const value = async (label) => page.getByLabel(label,{exact:true}).inputValue();
  const scene = async () => ({x:await value('Waypoint 1 X'),z:await value('Waypoint 1 Z'),x2:await value('Waypoint 2 X'),z2:await value('Waypoint 2 Z'),speed:await value('Travel speed'),phase1:await value('Phase starts at path fraction 1'),clip1:await value('Animation clip 1'),phase2:await value('Phase starts at path fraction 2'),clip2:await value('Animation clip 2'),wait:await value('Wait action 1'),duration:await value('Custom wait duration 1')});
  try {
    await page.goto(origin+'/#/playground/plan');
    await page.getByRole('searchbox',{name:'Search assets'}).fill('Cyclist');
    await page.getByRole('button',{name:/^Cyclist\b/}).first().click();
    await page.getByRole('button',{name:'Add waypoint'}).click();
    for (const [label,text] of [['Waypoint 1 X','8.123456'],['Waypoint 1 Z','-0.123456'],['Travel speed','4.272566008882119']]) { const input=page.getByLabel(label,{exact:true}); await input.fill(text); await input.blur(); }
    await page.getByRole('button',{name:'Add waypoint'}).click();for (const [label,text] of [['Waypoint 2 X','8.127456'],['Waypoint 2 Z','-0.123456']]) { const input=page.getByLabel(label,{exact:true}); await input.fill(text); await input.blur(); }
    await page.getByRole('button',{name:'Add clip phase'}).click();
    await page.getByLabel('Animation clip 1',{exact:true}).selectOption('brake-and-stop');
    await page.getByRole('button',{name:'Add clip phase'}).click();
    await page.getByLabel('Animation clip 1',{exact:true}).selectOption('dismount');
    await page.getByRole('button',{name:'Add wait action'}).click();
    await page.getByLabel('Wait action 1',{exact:true}).selectOption('dismount');
    await page.getByLabel('Wait duration 1',{exact:true}).selectOption('custom');
    await page.getByLabel('Custom wait duration 1',{exact:true}).fill('2.3456789');
    await page.getByLabel('Custom wait duration 1',{exact:true}).blur();
    const expected=await scene(); await page.getByRole('button',{name:'Copy link',exact:true}).click();
    const link=await page.evaluate(()=>window.__copied); assert(link);
    const recipient=await browser.newContext({viewport:{width:390,height:844},locale:'en-US'});page=await recipient.newPage();await page.goto(link); await page.getByRole('button',{name:'Use the linked composition'}).click();
    await page.locator('[data-placement]:visible').first().click();await page.waitForFunction(()=>document.querySelector('select[aria-label="Animation clip 1"]')?.value==='dismount',null,{timeout:30000}); const actual=await scene(); assert.deepEqual(actual,expected);await recipient.close();
    console.log(JSON.stringify({engine:selected,expected,actual,link}));
    const empty=await browser.newContext({viewport:{width:390,height:844},locale:'en-US'});
    await empty.addInitScript(()=>Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{window.__copied=text;}}}));
    const source=await empty.newPage();await source.goto(origin+'/#/playground/plan');await source.getByRole('button',{name:'Copy link',exact:true}).click();const emptyLink=await source.evaluate(()=>window.__copied);assert(emptyLink);
    await source.getByRole('searchbox',{name:'Search assets'}).fill('Walking Commuter');await source.getByRole('button',{name:/^Walking Commuter\b/}).first().click();assert.equal(await source.locator('[data-placement]:visible').count(),1);
    await source.goto(emptyLink);await source.getByRole('button',{name:'Use the linked composition'}).click();assert.equal(await source.locator('[data-placement]:visible').count(),0);console.log(JSON.stringify({engine:selected,emptyLink,emptyApplied:true}));await empty.close();
  } finally { await context.close();await browser.close(); }
})().catch(error=>{console.error(error);process.exitCode=1});
