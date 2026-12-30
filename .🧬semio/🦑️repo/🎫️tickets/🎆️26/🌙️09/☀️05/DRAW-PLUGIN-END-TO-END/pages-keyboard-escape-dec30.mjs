/** ⌨️ Exercises keyboard draft cancellation against an exact Draw release. */
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {dirname,isAbsolute,join,relative,resolve,sep} from 'node:path';
import {fileURLToPath} from 'node:url';
import {preflightPagesPinV1} from './pages-smoke-pin-dec30.mjs';
import {mobilePinnedNavigateV1} from './mobile-rectangle-dec30.mjs';
import {keyboardEscapeJourneyV1,keyboardEscapeSelectorsV1 as select} from './keyboard-escape-dec30.mjs';
const args=process.argv.slice(2),flag=name=>{const i=args.indexOf(name);if(i<0)return undefined;assert(args[i+1]&&!args[i+1].startsWith('--'),name+' needs a value');return args[i+1];};
const origin=flag('--serve'),version=flag('--release-version'),locale=flag('--locale'),outputArg=flag('--output');
assert(origin&&/^[a-f0-9]{64}$/u.test(version??'')&&['en','de'].includes(locale)&&outputArg,'Expected --serve, --release-version SHA-256, --locale en|de and --output');
const ticket=dirname(fileURLToPath(import.meta.url)),generated=resolve(ticket,'🗑️generated'),output=resolve(outputArg),local=relative(generated,output);
assert(local&&!isAbsolute(local)&&local!=='..'&&!local.startsWith('..'+sep),'Output must be a fresh directory within the ticket generated folder');await mkdir(output,{recursive:false});
const fixture=JSON.parse(await readFile(new URL('./keyboard-escape-dec30.json',import.meta.url),'utf8'));
const report={origin,version,locale,phase:'preflight',steps:[],errors:[],status:'running'};const save=()=>writeFile(join(output,'keyboard-escape.json'),JSON.stringify(report,null,2)+'\n');
const phase=async name=>{report.phase=name;report.steps.push(name);console.log('[draw-keyboard] '+name);await save();};
let browser,page;
try{
 await phase('preflight');const pin=await preflightPagesPinV1(origin,version);report.release=pin;
 const tests=resolve('✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser'),require=createRequire(join(tests,'🟦️.mjs'));
 const {repoCacheDirectory}=require(resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts'));
 process.env.PLAYWRIGHT_BROWSERS_PATH??=repoCacheDirectory(process.cwd(),'tools','ms-playwright');
 const {chromium}=require('playwright');browser=await chromium.launch({headless:true,args:['--use-angle=swiftshader','--enable-unsafe-swiftshader','--enable-unsafe-webgpu']});report.browserVersion=browser.version();
 const context=await browser.newContext({locale,viewport:{width:1600,height:1000}});page=await context.newPage();
 page.on('pageerror',error=>report.errors.push({phase:report.phase,error:String(error)}));page.on('console',message=>{if(message.type()==='error'||message.text().includes('refused: dispatch-failed'))report.errors.push({phase:report.phase,error:message.text()});});
 const target=new URL(origin);target.searchParams.set('plugin','draw');await phase('cold');
 await mobilePinnedNavigateV1(page,target,pin,'cold',()=>page.goto(target.href,{waitUntil:'domcontentloaded',timeout:180000}));
 await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:180000});assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),'draw');assert.equal(await page.evaluate(()=>document.documentElement.lang),locale);
 const canvas=page.locator(select.canvas).first(),surface=page.locator(select.surface).first(),status=page.locator(select.status).first(),pen=page.locator(select.pen).first();await canvas.waitFor({state:'visible',timeout:90000});
 const engagement=page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();if(!await status.isVisible())await engagement.click();
 if(!await pen.isVisible()){const unfold=page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first();if(await unfold.isVisible())await unfold.click();const drawing=page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first();if(!await pen.isVisible()&&await drawing.isVisible())await drawing.click();}
 await pen.click({timeout:15000});await page.waitForFunction(()=>document.querySelector('[data-surface-role="editor"] [data-drawing-surface]')?.getAttribute('data-canvas-keyboard-utility')==='pen',undefined,{timeout:30000});
 const layers=async expected=>{await page.waitForTimeout(1500);await page.waitForFunction(({selector,expected})=>{const m=document.querySelector(selector)?.textContent?.match(/(\d+) (?:layers?|Ebenen?)/);return m&&Number(m[1])===expected;},{selector:select.status,expected},{timeout:30000});report.steps.push('layers:'+expected);await save();};
 const press=async key=>{await surface.focus();assert(await surface.evaluate(element=>document.activeElement===element),'Keyboard surface did not focus');await page.keyboard.press(key);if(key==='ArrowRight')await page.locator('[data-canvas-keyboard-cursor]').first().waitFor({state:'attached',timeout:30000});await page.waitForTimeout(key==='Enter'?400:150);};
 await keyboardEscapeJourneyV1({phase,press,layers},fixture,process.platform==='darwin'?'Meta':'Control');assert.equal(report.errors.length,0,JSON.stringify(report.errors));report.status='passed';await phase('complete');
}catch(error){report.status='failed';report.failure={phase:report.phase,message:String(error)};console.error('[draw-keyboard] '+JSON.stringify(report.failure));if(page)await page.screenshot({path:join(output,'failure.png'),timeout:5000}).catch(()=>undefined);process.exitCode=1;}
finally{await save();await browser?.close().catch(()=>undefined);}
