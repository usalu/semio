import {createHash} from 'node:crypto';
import {existsSync,readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {updates} from './ifc2x3-material-replace-integration-overlay.ts';
import plan from './ifc2x3-material-replace-plan.json';
export {plan};
const hash=(v:string|Uint8Array)=>createHash('sha256').update(v).digest('hex');
/** 🔒 Return the candidate only when every source and transformed byte matches the frozen plan. */
export function guardedUpdates(){const candidate=updates(),out=new Map<string,string>();if(candidate.size!==plan.length)throw Error('material plan size');for(const row of plan){const path=resolve(row.file),before=existsSync(path)?readFileSync(path):null,after=candidate.get(path);if((before===null?null:hash(before))!==row.before||after===undefined||hash(after)!==row.after||Buffer.byteLength(after)!==row.bytes)throw Error('material plan mismatch: '+row.file);out.set(path,after)}return out}

/** 🧱 Retain the registered test separately until its current aggregate completes. */
export function guardedProductionUpdates(){return new Map([...guardedUpdates()].filter(([path])=>!path.endsWith("/ifc2x3-direct-material-browser.test.ts")))}
/** 🧪 Apply the changed-expectation test after the current aggregate completes. */
export function guardedTestUpdates(){const row=plan.find(item=>item.file.endsWith('/ifc2x3-direct-material-browser.test.ts'));if(!row)throw Error('missing test plan');const file=resolve(row.file),before=readFileSync(file,'utf8');if(hash(before)!==row.before)throw Error('test preimage');const one=(source:string,old:string,next:string)=>{if(source.split(old).length!==2)throw Error('test anchor');return source.replace(old,()=>next)};let after=one(before,'a shared material is clearly refused without an edit form','a shared material cannot be renamed but its singleton assignment can be replaced');after=one(after,'await page.waitForFunction(()=>document.querySelector("#material-status")?.textContent?.includes("shared or unavailable"));expect(await page.locator("#create-material-assignment").isHidden()).toBe(true)',`await page.locator('#material-rows button[data-material-id="52"]').waitFor({state:"visible"});await page.locator("#material-create-title").click();expect(await page.locator("#material-create-name").isHidden()).toBe(true);expect(await page.locator("#material-create-existing").isVisible()).toBe(true)`);if(hash(after)!==row.after||Buffer.byteLength(after)!==row.bytes)throw Error('test postimage');return new Map([[file,after]])}
