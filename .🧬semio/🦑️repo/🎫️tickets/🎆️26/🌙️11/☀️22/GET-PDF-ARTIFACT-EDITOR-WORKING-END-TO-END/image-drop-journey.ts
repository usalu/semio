import { firstPaperBounds, fixtures, runSteps, session, verdicts } from './journey-kit.ts';
import { python } from './command-python.ts';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Browser } from 'playwright';

const oracle = (...args: string[]) => {
  const r = Bun.spawnSync([...python, join(import.meta.dir, 'image-drop-journey-oracle.py'), ...args], { stdout: 'pipe', stderr: 'pipe' });
  return { ok: r.exitCode === 0, output: (r.stdout.toString() + r.stderr.toString()).slice(-3000) };
};
async function journey(browser: Browser, language: 'en' | 'de') {
  const pane = await session(browser, language === 'de' ? 'de-DE' : 'en-US', 'image-drop-' + language);
  const folder = join(fixtures, 'image-drop-' + language);
  try {
    const created = oracle('create', folder);
    if (!created.ok) throw new Error(created.output);
    const opened = await pane.open(join(folder, 'input.pdf'));
    if (!opened.notice.includes('file-opened')) throw new Error(opened.notice);
    const canvas = pane.page.locator('.semio-canvas-2d-host canvas').first();
    await canvas.waitFor({ state: 'visible', timeout: 15000 });
    const paper = await canvas.evaluate(firstPaperBounds);
    if (!paper) throw new Error('First paper bounds unavailable');
    const x = paper.left + 306 * paper.zoom, y = paper.top + 396 * paper.zoom;
    const hit = await pane.page.evaluate(({x,y}) => {
      const target = document.elementFromPoint(x,y);
      return { canvas: target?.matches('.semio-canvas-2d-host canvas') ?? false, tag: target?.tagName };
    }, {x,y});
    if (!hit.canvas) throw new Error('Drop point is covered by ' + hit.tag);
    const png = (await readFile(join(folder, 'witness.png'))).toString('base64');
    const transfer = await pane.page.evaluateHandle((value) => {
      const data = Uint8Array.from(atob(value), c => c.charCodeAt(0));
      const dt = new DataTransfer();
      dt.items.add(new File([data], 'witness.png', {type:'image/png'}));
      return dt;
    }, png);
    await canvas.dispatchEvent('dragenter', { dataTransfer: transfer, clientX:x, clientY:y });
    await canvas.dispatchEvent('dragover', { dataTransfer: transfer, clientX:x, clientY:y });
    const indicator = pane.page.locator('[data-media-drop-indicator]');
    await indicator.waitFor({state:'visible', timeout:10000});
    await canvas.dispatchEvent('drop', { dataTransfer: transfer, clientX:x, clientY:y });
    await transfer.dispose();
    await pane.page.getByRole('status').filter({ hasText: language === 'de' ? 'Eingefügte Dateien: 1' : 'Files inserted: 1' }).waitFor({state:'attached',timeout:30000});
    verdicts.push({step: language + ': image drop admitted on visible page', pass:true, evidence:{paper,x,y,hit}});
    const saved = await pane.save('image-drop-' + language + '.pdf');
    const proof = oracle('check', saved.path);
    verdicts.push({step: language + ': save retains image and placement',pass:proof.ok,evidence:proof});
    if (!proof.ok) throw new Error(proof.output);
    const reopened = await pane.open(saved.path);
    if (!reopened.notice.includes('file-opened')) throw new Error(reopened.notice);
    const savedAgain = await pane.save('image-drop-' + language + '-reopened.pdf');
    const reopenedProof = oracle('check', savedAgain.path);
    verdicts.push({step: language + ': reopened image survives second save',pass:reopenedProof.ok,evidence:reopenedProof});
    if (!reopenedProof.ok) throw new Error(reopenedProof.output);
  } finally { await pane.context.close(); }
}
await runSteps(['en', 'de'], { en: browser => journey(browser, 'en'), de: browser => journey(browser, 'de') });
