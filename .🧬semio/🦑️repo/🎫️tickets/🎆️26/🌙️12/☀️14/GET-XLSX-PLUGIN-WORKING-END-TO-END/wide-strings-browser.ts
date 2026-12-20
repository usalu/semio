import { strict as assert } from 'node:assert';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { session } from './xlsx-window-model-harness.ts';
const out = join(import.meta.dir, '🗑️generated/wide-strings');
const count = process.argv[3] === 'small' ? 16 : 16_384;
const filename = count === 16 ? 'small-strings.xlsx' : 'wide-strings.xlsx';
const expected = `wide-${String(count - 1).padStart(5, '0')}`;
const s = await session('en', process.argv[2] ?? 'http://127.0.0.1:6272/', out);
await s.page.addInitScript(() => localStorage.setItem('SEMIO_RUNTIME_DIAGNOSTICS_INSTANCE_RETIREMENT', '1'));
const errors: string[] = [];
const transferFailures: string[] = [];
s.page.on('console', message => {
  if (message.type() === 'warning' && message.text().includes('file-open-failed')) transferFailures.push(message.text());
  if (message.type() === 'error' || /predecessor .*retirement failed/i.test(message.text())) errors.push(message.text());
});
s.page.on('pageerror', e => errors.push(e.message));
const role = (name: 'editor' | 'viewer') => s.page.locator(`[id="playground.navbar.roles.${name}"]`);
const read = () => s.page.getByRole('grid', { name: 'Wide', exact: true })
  .locator('[role="row"][aria-rowindex="2"] [role="gridcell"][aria-colindex="1"]:visible').first();
const cell = async () => { const e = read(); const field = e.locator('input,textarea').first(); return await field.count() ? field.inputValue() : (await e.innerText()).trim(); };
const visible = async () => (await read().isVisible().catch(() => false)) && (await cell().catch(() => '')) === expected;
const ids = async () => [...new Set(await s.windowIds())];
let traceTimer: ReturnType<typeof setTimeout> | undefined;
const diagnostic = async () => {
  if (process.env.XLSX_WIDE_PROFILE !== '1') return;
  const cdp = await s.page.context().newCDPSession(s.page);
  await cdp.send('Debugger.enable');
  cdp.on('Debugger.paused', ({callFrames}) => {
    console.log(JSON.stringify({sourceReopenFrames: callFrames.slice(0, 35).map(frame => ({
      function: frame.functionName, url: frame.url, location: frame.location,
    }))}));
    void cdp.send('Debugger.resume').catch(() => undefined);
  });
  const scripts = new Map<string,string>();
  cdp.on('Debugger.scriptParsed', event => { if (event.url) scripts.set(event.scriptId, event.url); });
  await cdp.send('Profiler.enable');
  await cdp.send('Profiler.start');
  traceTimer = setTimeout(() => {
    void cdp.send('Profiler.stop').then(({profile}) => {
      const byHits = profile.nodes.sort((first, second) => (second.hitCount ?? 0) - (first.hitCount ?? 0));
      console.log(JSON.stringify({sourceReopenProfile: byHits.slice(0, 30).map(node => ({
        count: node.hitCount, ...node.callFrame, url: node.callFrame.url || scripts.get(node.callFrame.scriptId),
      }))}));
    }).catch(() => undefined);
    void cdp.send('Debugger.pause').catch(() => undefined);
  }, 15_000);
};
const predecessorRetired = (since: number) => s.waitFor(90_000, () => s.page.evaluate(since => {
  type Owner = {pluginId: string; instanceId: number};
  const retiring = performance.getEntriesByName('semio.session.predecessor.retiring', 'mark') as PerformanceMark[];
  const retired = performance.getEntriesByName('semio.instance.lifecycle.retired', 'mark') as PerformanceMark[];
  return retiring.find(mark => {
    const owner = mark.detail as Owner;
    return mark.startTime >= since && retired.some(receipt => {
      const completed = receipt.detail as Owner;
      return receipt.startTime >= mark.startTime && owner.pluginId === completed.pluginId && owner.instanceId === completed.instanceId;
    });
  })?.detail as Owner | undefined;
}, since));
try {
 await s.boot(); assert.deepEqual(s.verdicts.filter(v => v.status === 'fail'), []);
 const editor = 's.stdio.xlsx@ecma-376/transitional#editor', viewer = 's.stdio.xlsx@ecma-376/transitional#viewer';
 const opened = await s.openViaPicker(new Uint8Array(readFileSync(join(out, filename))), filename, 2, editor);
 assert(opened.opened.length >= 2, JSON.stringify(opened));
 console.log(`Opened ${filename} through the picker with ${opened.opened.length} active windows`);
 assert(await s.waitFor(120_000, visible), 'The opened editor shows Wide!A1');
 console.log(`Editor displays Wide!A1=${expected}`);
 const sourceTab = s.page.locator('[data-slot="mode-dock-tabs"]').getByRole('tab', {name: 'Source', exact: true});
 const selectSource = async () => {
   if ((await sourceTab.getAttribute('aria-selected')) !== 'true') await sourceTab.press('Enter');
   assert(await s.waitFor(15_000, async () => (await sourceTab.getAttribute('aria-selected')) === 'true'), 'The Source tab is selected');
 };
 await selectSource();
 const source = s.page.locator('[data-surface-id*="s.stdio.window.snapshot-source"] textarea:visible:not([disabled])').first();
 const host = s.page.locator('[data-surface-id*="s.stdio.window.snapshot-source"]:visible').first();
 const pages = host.getByRole('combobox', {name: 'Page', exact: true});
 const findPage = async (needle: string) => {
   const total = await pages.locator('option').count();
   assert(total > 1, 'Large Source exposes multiple editable pages');
   for (let i = total - 1; i >= 0; i--) {
     await pages.selectOption(String(i));
     if ((await source.inputValue()).includes(needle)) return i;
   }
   throw new Error(`Source pages do not contain ${needle}`);
 };
 const sourceBytes = count === 16 ? await s.waitFor(120_000, async () => {
   if (!(await source.isVisible())) return null;
   return source.evaluate((field, last) => {
     const text = (field as HTMLTextAreaElement).value;
     if (!text.includes('wide-00007') || !text.includes(last)) return null;
     JSON.parse(text);
     return new TextEncoder().encode(text).length;
   }, expected).catch(() => null);
 }) : null;
 if (count === 16) {
   assert(sourceBytes && sourceBytes > 200, 'Source displays the complete editable JSON');
   console.log(`Source restored ${sourceBytes} bytes of valid JSON`);
 } else {
   assert(await s.waitFor(120_000, async () => await pages.isVisible().catch(() => false)), 'The paged Source is ready');
   const page = await findPage(expected);
   assert((await source.inputValue()).length <= 16_384, 'The Source page is bounded');
   console.log(`Source page ${page + 1} contains ${expected}`);
 }
 for (const [next, app] of [['viewer', viewer], ['editor', editor]] as const) {
   const since = await s.page.evaluate(() => performance.now());
   await role(next).click();
   assert(await s.waitFor(60_000, async () => (await role(next).getAttribute('data-app-id')) === app && await visible()), `${next} role and Wide!A1`);
   console.log(`${next} shows Wide!A1=${expected}, awaiting predecessor retirement`);
   const retired = await predecessorRetired(since);
   assert(retired, `${next} switch must retire the predecessor instance`);
   assert(await visible(), `${next} role retains Wide!A1 after predecessor retirement`);
   console.log(`${next} switch retired ${retired.pluginId} instance ${retired.instanceId}`);
 }
 await selectSource();
 const sourceContains = (value: string) => source.evaluate(
   (field, text) => (field as HTMLTextAreaElement).value.includes(text), value, {timeout: 2_000},
 ).catch(() => false);
 assert(await s.waitFor(120_000, async () => {
   if ((await sourceTab.getAttribute('aria-selected')) !== 'true') await selectSource();
   return count === 16 ? sourceContains(expected) : pages.isVisible().catch(() => false);
 }), 'The editor restores the paged draft after switching roles');
 if (count === 16_384) await findPage(expected);
 console.log('The editor restored the Source draft after switching roles');
 if (count === 16_384) {
   await diagnostic();
   const original = await source.inputValue();
   console.log('Read the original Source page');
   const updated = 'W' + expected.slice(1);
   const replaceValue = async () => {
     await source.focus();
     console.log('Focused the native Source editor');
     await source.evaluate((field, value) => {
       const textarea = field as HTMLTextAreaElement;
       const start = textarea.value.indexOf(value);
       if (start < 0) throw new Error('The original shared string is absent from Source');
       textarea.setSelectionRange(start, start + 1);
     }, expected);
     console.log('Selected the shared-string range in Source');
     await s.page.keyboard.press("Shift+KeyW");
     console.log('Entered the replacement in Source');
     await s.page.keyboard.press('Tab');
     assert(await sourceContains(updated), 'The complete Source draft contains the changed string');
   };
   const apply = host.getByRole('button', {name: 'Apply', exact: true});
   const discard = host.getByRole('button', {name: 'Discard', exact: true});
   await replaceValue();
   if (process.env.XLSX_WIDE_SKIP_APPLY === '1') {
     const faultCursor = s.faults.length;
     await apply.click();
     const sourceAlert = host.getByRole('alert').first();
     assert(await s.waitFor(30_000, async () => (await sourceAlert.innerText().catch(() => '')) === 'The source draft is too large to apply.'), 'Oversized Source Apply is refused explicitly');
     assert(await sourceContains(updated), 'Refusal preserves the edited page');
     assert(await visible(), 'Refusal preserves Wide!A1');
     const expectedFaults = s.faults.slice(faultCursor).filter(fault => fault.includes('renderer.invocation.command-too-large'));
     assert(expectedFaults.length <= 1, 'At most one matching capacity refusal is expected');
     for (const fault of expectedFaults) s.faults.splice(s.faults.indexOf(fault), 1);
     console.log('Oversized Apply was refused; edited draft and workbook remained intact');
   }
   await discard.click();
   console.log('Discard submitted for the complete Source draft');
   assert(await s.waitFor(45_000, async () => (await source.inputValue()) === original), 'Discard restores the original page exactly');
   assert(await visible(), 'Discard preserves Wide!A1');
   if (process.env.XLSX_WIDE_SKIP_APPLY === '1') {
     const next = 'grid-wide-edited';
     const grid = read(), field = grid.locator('input,textarea').first();
     await grid.click();
     await field.fill(next);
     await field.press('Enter');
     assert(await s.waitFor(90_000, async () => (await cell().catch(() => '')) === next && (await field.getAttribute('data-draft-dirty').catch(() => 'pending')) === null), 'Grid edit commits');
     const saved = await s.download(async () => { await s.clickAction('saveArtifactFile'); }, join(out, 'wide-grid-saved.xlsx'), 120_000);
     assert(saved.ok, `Grid edit downloads: ${JSON.stringify(saved.notes)}`);
     await s.openViaPicker(new Uint8Array(readFileSync(saved.path)), 'g.xlsx', 2, editor);
     assert(await s.waitFor(120_000, async () => (await cell().catch(() => '')) === next), 'Saved workbook reopens with grid edit');
     console.log('Grid edit saved and reopened successfully after guarded Source refusal');
   } else {
   await replaceValue();
   await apply.click();
   console.log('Apply submitted for the complete Source draft');
   const sourceAlert = host.getByRole('alert').first();
   assert(await s.waitFor(120_000, async () => {
     if (await sourceAlert.isVisible()) throw new Error(await sourceAlert.innerText());
     return (await cell().catch(() => '')) === updated;
   }), 'Apply updates Wide!A1');
   assert(await s.waitFor(120_000, async () => await sourceContains(updated) && await apply.isDisabled()), 'The applied source returns as a clean draft');
   console.log(`Source Discard preserved Wide!A1, and Apply changed it to ${updated}`);
   }
 }
 assert.deepEqual(s.faults, []);
 assert.deepEqual(errors, []);
 console.log(`PASS ${count} shared strings: open, predecessor retirement acknowledged, viewer/editor and cell value`);
} catch (error) {
 await s.shot(`shared-strings-${count}-failure`);
 const visibleText = await Promise.race([
   s.page.evaluate(() => document.body.innerText.slice(0, 4_000)).catch(() => ''),
   new Promise<string>(resolve => setTimeout(() => resolve('Timed out reading visible text'), 3_000)),
 ]);
 const dock = await s.page.locator('[data-slot="mode-dock-tabs"] [role="tab"]').evaluateAll(tabs => tabs.map(tab => ({
   label: tab.textContent,
   selected: tab.getAttribute('aria-selected'),
   stack: tab.parentElement?.getAttribute('data-stack-active'),
   global: tab.parentElement?.getAttribute('data-active'),
 }))).catch(() => []);
 console.error(JSON.stringify({
   notices: await s.notices().catch(() => []),
   faults: s.faults, errors, transferFailures, windows: await ids().catch(() => []),
   visibleText, dock,
 }));
 throw error;
} finally {
 clearTimeout(traceTimer);
 await s.browser.close();
}
