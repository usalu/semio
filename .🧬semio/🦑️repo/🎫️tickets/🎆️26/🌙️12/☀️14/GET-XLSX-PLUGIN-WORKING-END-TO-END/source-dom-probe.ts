import { join } from 'node:path';
import { session } from './xlsx-window-model-harness';
const s = await session('en', 'http://127.0.0.1:6272/', join(import.meta.dir, '🗑️generated/source-dom-probe'));
try {
 await s.boot();
 await s.page.locator('[data-slot="mode-dock-tabs"]').getByRole('tab', {name:'Source', exact:true}).click();
 await s.page.waitForTimeout(3000);
 const state = await s.page.evaluate(() => [...document.querySelectorAll('[data-surface-id]')].map(e => ({surface:e.getAttribute('data-surface-id'), ready:e.querySelector('[data-text-editor-ready]')?.getAttribute('data-text-editor-ready'), textareas:[...e.querySelectorAll('textarea')].map(t=>({id:t.id,label:t.getAttribute('aria-label'),disabled:t.disabled,length:t.value.length,readonly:t.readOnly,rect:{width:t.getBoundingClientRect().width,height:t.getBoundingClientRect().height}}))})));
 console.log(JSON.stringify(state));
} finally { await s.browser.close(); }
