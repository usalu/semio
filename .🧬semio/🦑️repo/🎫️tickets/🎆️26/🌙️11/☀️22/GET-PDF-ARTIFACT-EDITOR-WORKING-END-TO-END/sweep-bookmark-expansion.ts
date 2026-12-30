import type { Browser } from 'playwright';
import { join } from 'node:path';
import { python } from './command-python.ts';
import { consoleVerdict, out, reveal, runSteps, session, uiControl, verdicts } from './journey-kit.ts';
async function run(browser: Browser, language: 'en' | 'de') {
 const folder = join(out, 'bookmark-' + language), script = join(import.meta.dir, 'bookmark-expansion-oracle.py');
 const invoke = (...args: string[]) => { const r = Bun.spawnSync([...python, script, ...args], { stdout: 'pipe', stderr: 'pipe', timeout: 30000 }); if (r.exitCode !== 0) throw Error((r.stdout.toString() + r.stderr.toString()).slice(-1500)); return r.stdout.toString().trim().split('\n').map(line => JSON.parse(line)); };
 const result: any = { phase: 'fixture', proofs: [] };
 try {
  result.proofs.push(...invoke('fixture', folder));
  for (const kind of ['closed', 'leaf']) {
   const pane = await session(browser, language === 'en' ? 'en-US' : 'de-DE', 'bookmark-' + language + '-' + kind);
   try {
    result.phase = kind + '-open'; const opened = await pane.open(join(folder, kind + '.pdf'));
    if (!opened.notice.startsWith('shell.documentTransfer.file-opened|')) throw Error(opened.notice);
    await pane.showTab('pdf.outline');
    const key = 'pdf-outline-1-indent', selector = '[data-ui-node-key="' + key + '"], [id$="/' + key + '"]';
    if (!await reveal(pane.page, 'pdf.outline', selector)) throw Error('nest action unavailable for root sibling');
    const button = await uiControl(pane.page, key); if (!await button.isVisible()) throw Error('nest action hidden');
    result.phase = kind + '-nest'; await button.click();
    await pane.page.waitForFunction(() => !document.querySelector('[data-ui-node-key="pdf-outline-1"], [id$="/pdf-outline-1"]'), null, { timeout: 30000 });
    result.phase = kind + '-save'; const saved = await pane.save(language + '-bookmark-' + kind + '.pdf', 180000);
    if (!saved.bytes.byteLength) throw Error('empty saved PDF');
    result.proofs.push(...invoke('check', saved.path, kind, 'nested'));
    consoleVerdict(language + ' bookmark ' + kind, pane);
   } finally { await pane.context.close(); }
  }
  result.phase = 'complete';
 } catch (error) { result.error = String(error).slice(0,1200); }
 verdicts.push({ step: language + ': saved bookmark nesting preserves expansion', pass: result.phase === 'complete', evidence: result });
}
await runSteps(['en','de'], {en: browser => run(browser,'en'), de: browser => run(browser,'de')});
