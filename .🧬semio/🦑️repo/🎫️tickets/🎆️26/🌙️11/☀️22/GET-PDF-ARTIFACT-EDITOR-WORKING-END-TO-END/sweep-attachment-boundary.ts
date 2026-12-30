import type { Browser } from 'playwright';
import { join } from 'node:path';
import { python } from './command-python.ts';
import { panel, rowIndex } from './sweep-attachments-draft.ts';
import { consoleVerdict, out, runSteps, session, uiControl, verdicts } from './journey-kit.ts';
async function run(browser: Browser, language: 'en' | 'de') {
 const folder = join(out, 'boundary-' + language), script = join(import.meta.dir, 'attachment-boundary-oracle.py');
 const invoke = (...args: string[]) => { const r = Bun.spawnSync([...python, script, ...args], { stdout: 'pipe', stderr: 'pipe', timeout: 30000 }); if (r.exitCode !== 0) throw Error((r.stdout.toString() + r.stderr.toString()).slice(-1500)); return JSON.parse(r.stdout.toString().trim()); };
 const pane = await session(browser, language === 'en' ? 'en-US' : 'de-DE', 'attachment-boundary-' + language);
 const evidence: any = { phase: 'fixture' };
 try {
  evidence.source = invoke('fixture', folder);
  evidence.phase = 'open'; const opened = await pane.open(join(folder, 'source.pdf'));
  if (!opened.notice.startsWith('shell.documentTransfer.file-opened|')) throw Error(opened.notice);
  const body = await panel(pane, language);
  await body.getByText('long.bin', { exact: false }).first().waitFor({ state: 'visible', timeout: 30000 });
  await body.getByText('short.bin', { exact: false }).first().waitFor({ state: 'visible', timeout: 30000 });
  const long = await rowIndex(pane, 'long.bin'), short = await rowIndex(pane, 'short.bin');
  const unavailable = language === 'en' ? 'The attachment identifier is too long for these controls' : 'Die Kennung dieses Anhangs ist für diese Aktionen zu lang';
  const description = language === 'en' ? 'Description is too long to edit here' : 'Beschreibung ist hier zu lang zum Bearbeiten';
  await body.getByText(unavailable, { exact: true }).waitFor({ state: 'visible', timeout: 15000 });
  await body.getByText(description, { exact: true }).waitFor({ state: 'visible', timeout: 15000 });
  const key = (n: number, suffix: string) => '[data-ui-node-key="pdf-attachment-' + n + '-' + suffix + '"], [id$="/pdf-attachment-' + n + '-' + suffix + '"]';
  for (const suffix of ['download', 'remove', 'description']) if (await pane.page.locator(key(long, suffix)).count()) throw Error('long-key action present: ' + suffix);
  if (await pane.page.locator(key(short, 'description')).count()) throw Error('overlong description editor present');
  evidence.guard = true; evidence.phase = 'download'; const button = await uiControl(pane.page, 'pdf-attachment-' + short + '-download');
  const [download] = await Promise.all([pane.page.waitForEvent('download', { timeout: 90000 }), button.click()]);
  const file = join(out, language + '-boundary-short.bin'); await download.saveAs(file);
  if (download.suggestedFilename() !== 'short.bin') throw Error('download filename mismatch');
  evidence.download = invoke('download', file);
  evidence.phase = 'add'; const add = await uiControl(pane.page, 'pdf-attachments-add');
  const [chooser] = await Promise.all([pane.page.waitForEvent('filechooser', { timeout: 30000 }), add.click()]);
  await chooser.setFiles(join(folder, 'added.bin'));
  await body.getByText('added.bin', { exact: false }).first().waitFor({ state: 'visible', timeout: 60000 });
  evidence.added = true; evidence.phase = 'save'; const saved = await pane.save(language + '-boundary.pdf', 180000);
  if (!saved.bytes.byteLength) throw Error('empty download');
  evidence.readers = invoke('check', saved.path, 'added');
  evidence.phase = 'complete'; evidence.rows = { long, short }; evidence.bytes = saved.bytes.byteLength;
 } catch (error) { evidence.error = String(error).slice(0, 1200); }
 finally { verdicts.push({ step: language + ': attachment boundary isolation and custody', pass: evidence.phase === 'complete', evidence }); try { consoleVerdict(language + ' attachment boundary', pane); } finally { await pane.context.close(); } }
}
await runSteps(['en', 'de'], { en: browser => run(browser, 'en'), de: browser => run(browser, 'de') });
