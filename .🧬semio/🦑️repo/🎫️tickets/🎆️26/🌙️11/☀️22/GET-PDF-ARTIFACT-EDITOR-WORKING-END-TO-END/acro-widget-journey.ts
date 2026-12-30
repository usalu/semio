import { firstPaperBounds, fixtures, runSteps, session, verdicts } from './journey-kit.ts';
import { python } from './command-python.ts';
import { join } from 'node:path';
import type { Browser } from 'playwright';

const fixture = join(fixtures, 'acro-widget', 'acro-widget.pdf');
const oracle = (...args: string[]) => {
  const r = Bun.spawnSync([...python, join(import.meta.dir, 'acro-widget-oracle.py'), ...args], { stdout: 'pipe', stderr: 'pipe' });
  return { ok: r.exitCode === 0, output: (r.stdout.toString() + r.stderr.toString()).slice(-3000) };
};
type Pane = Awaited<ReturnType<typeof session>>;
async function clickWidget(pane: Pane, x: number, y: number) {
  const canvas = pane.page.locator('.semio-canvas-2d-host canvas').first();
  const paper = await canvas.evaluate(firstPaperBounds);
  if (!paper) throw new Error('First page bounds unavailable');
  const zoom = paper.zoom * 612 / 300;
  const point = { x: paper.left + x * zoom, y: paper.top + y * zoom };
  const hit = await pane.page.evaluate(({x,y}) => {
    const e = document.elementFromPoint(x,y);
    const rail = e?.closest('[data-slot="window-engagement-overlay"]:not([data-folded])');
    return { canvas: e?.matches('.semio-canvas-2d-host canvas') ?? false, fold: rail?.querySelector('[id$=".engagement.toggle"]')?.id, top: e?.tagName };
  }, point);
  if (hit.fold) { await pane.page.locator('[id="' + hit.fold + '"]').click(); return clickWidget(pane, x, y); }
  if (!hit.canvas) throw new Error('Widget covered by ' + hit.top);
  await pane.page.mouse.click(point.x, point.y);
  return { point, paper, zoom, hit };
}
async function snapshot(pane: Pane, stage: string, hit: unknown) {
  const ui = await pane.page.evaluate(() => ({ tabs: [...document.querySelectorAll('[role=tab]')].map(e => ({ id: e.id, selected: e.getAttribute('aria-selected'), text: e.textContent?.trim().slice(0,80) })), object: [...document.querySelectorAll('[id=\"pdf.object\"]')].map(e => ({ text: e.textContent?.trim().slice(0,1500), controls: [...e.querySelectorAll('input,textarea,button,[role=treeitem]')].map(c => ({ id: c.id, role: c.getAttribute('role'), label: c.getAttribute('aria-label'), text: c.textContent?.trim().slice(0,80), value: (c as HTMLInputElement).value })).slice(0,40) })) }));
  await pane.shot('acro-widget-' + stage);
  return { hit, ui };
}
async function journey(browser: Browser, language: 'en' | 'de') {
  const pane = await session(browser, language === 'de' ? 'de-DE' : 'en-US', 'acro-widget-' + language);
  const input = pane.page.locator('[id="pdf.object"]').getByRole('textbox', { name: language === 'de' ? 'Feldwert' : 'Field value', exact: true }).first();
  try {
    const generated = oracle('fixture', fixture);
    if (!generated.ok) throw new Error(generated.output);
    const opened = await pane.open(fixture);
    if (!opened.notice.includes('file-opened')) throw new Error(opened.notice);
    await pane.page.waitForTimeout(2500);
    await pane.showTab('pdf.object');
    const firstHit = await clickWidget(pane, 100, 30);
    await input.waitFor({ state: 'visible', timeout: 15000 }).catch(async error => { const evidence = await snapshot(pane, language + '-selection-failed', firstHit); verdicts.push({ step: language + ': Object selection diagnostics', pass: false, evidence }); throw error; });
    const initial = await input.inputValue();
    if (initial !== 'Ada') throw new Error('Clicked wrong widget: ' + initial);
    await input.fill('Grace'); await input.press('Enter');
    await pane.page.waitForTimeout(1500);
    await pane.press('undo'); await pane.page.waitForTimeout(1500);
    const undo = await input.inputValue();
    await pane.press('redo'); await pane.page.waitForTimeout(1500);
    const redo = await input.inputValue();
    verdicts.push({ step: language + ': canvas widget to Object field, undo and redo', pass: initial === 'Ada' && undo === 'Ada' && redo === 'Grace', evidence: { initial, undo, redo } });
    await pane.showTab('pdf.object');
    const checkboxHit = await clickWidget(pane, 30, 90);
    const checked = pane.page.getByText(language === 'de' ? /Aktiviert/ : /Checked/).first();
    await checked.waitFor({state:'visible',timeout:15000}).catch(async error => { const evidence = await snapshot(pane, language + '-checkbox-failed', checkboxHit); verdicts.push({ step: language + ': checkbox selection diagnostics', pass: false, evidence }); throw error; }); await checked.click();
    await pane.page.waitForTimeout(1500);
    const saved = await pane.save('acro-widget-' + language + '.pdf');
    const proof = oracle('check', saved.path, 'Grace', 'Off');
    verdicts.push({ step: language + ': saved text and non-Yes checkbox verified', pass: proof.ok, evidence: proof });
    const checkedAgain = pane.page.getByText(language === 'de' ? /Aktiviert/ : /Checked/).first();
    await checkedAgain.click();
    await pane.page.waitForTimeout(1500);
    const onSave = await pane.save('acro-widget-' + language + '-on.pdf');
    const onProof = oracle('check', onSave.path, 'Grace', 'Approved');
    verdicts.push({ step: language + ': checkbox restores non-Yes on-state', pass: onProof.ok, evidence: onProof });
    const reopened = await pane.open(onSave.path);
    await pane.page.waitForTimeout(2500);
    await pane.showTab('pdf.object');
    const reopenedHit = await clickWidget(pane, 100, 30);
    await input.waitFor({state:'visible',timeout:15000}).catch(async error => { const evidence = await snapshot(pane, language + '-reopen-selection-failed', reopenedHit); verdicts.push({ step: language + ': reopen selection diagnostics', pass: false, evidence }); throw error; });
    const reopenedText = await input.inputValue();
    const savedAgain = await pane.save('acro-widget-' + language + '-reopened.pdf');
    const reopenedProof = oracle('check', savedAgain.path, 'Grace', 'Approved');
    verdicts.push({ step: language + ': reopen preserves edited form', pass: reopened.notice.includes('file-opened') && reopenedText === 'Grace' && reopenedProof.ok, evidence: { reopenedText, proof: reopenedProof, notice: reopened.notice } });
  } finally { await pane.context.close(); }
}
await runSteps(['en', 'de'], { en: browser => journey(browser, 'en'), de: browser => journey(browser, 'de') });
