import type { Browser } from 'playwright';
import { join } from 'node:path';
import { python } from './command-python.ts';
import { consoleVerdict, out, runSteps, session, verdicts } from './journey-kit.ts';
import { compareThumbnail, measureThumbnail } from './thumbnail-witness.mjs';

const source = join(out, 'thumbnail-fixture.pdf');
const result = Bun.spawnSync([...python, join(import.meta.dir, 'thumbnail-witness.py'), 'fixture', source], { stdout: 'pipe', stderr: 'pipe' });
if (result.exitCode !== 0) throw new Error(result.stderr.toString());
const reference = JSON.parse(result.stdout.toString());
await Bun.write(join(out, 'thumbnail-reference.json'), JSON.stringify(reference, null, 2));

async function run(browser: Browser, language: 'en' | 'de') {
  const pane = await session(browser, language === 'en' ? 'en-US' : 'de-DE', `thumbnail-${language}`);
  const evidence: Record<string, unknown> = { phase: 'open', sha256: reference.sha256, reference: reference.pages };
  let pass = false;
  try {
    const opened = await pane.open(source, 180_000);
    if (!opened.notice.startsWith('shell.documentTransfer.file-opened|')) throw new Error(opened.notice);
    evidence.phase = 'images';
    await pane.showTab('pdf.thumbnails');
    const selector = '[data-ui-node-key="pdf-thumbnails"] [data-tree-window-row]';
    await pane.page.waitForFunction(({ selector, language }) => {
      const roots = document.querySelectorAll('[data-ui-node-key="pdf-thumbnails"]');
      if (roots.length !== 1 || roots[0].querySelectorAll('img').length !== 3) return false;
      const root = roots[0];
      return [1, 2, 3].every(position => {
        const rows = root.querySelectorAll(`[data-tree-window-row][aria-posinset="${position}"]`);
        if (rows.length !== 1 || !(rows[0].textContent ?? '').trim().startsWith(`${language === 'en' ? 'Page' : 'Seite'} ${position} / 3`)) return false;
        const images = rows[0].nextElementSibling?.querySelectorAll('img');
        return images?.length === 1 && images[0].complete && images[0].naturalWidth > 0 && images[0].naturalHeight > 0;
      });
    }, { selector, language }, { timeout: 45_000 });
    const decoded = await pane.page.evaluate(selector => [1, 2, 3].map(position => {
      const row = document.querySelector(`${selector}[aria-posinset="${position}"]`)!;
      const image = row.nextElementSibling!.querySelector('img')!;
      const width = image.naturalWidth, height = image.naturalHeight;
      if (width !== 96 || height !== 96) throw new Error("Unexpected square thumbnail dimensions");
      const canvas = document.createElement('canvas'); canvas.width = width; canvas.height = height;
      const context = canvas.getContext('2d')!; context.drawImage(image, 0, 0);
      const rgba = Array.from(context.getImageData(0, 0, width, height).data);
      return { position, label: (row.textContent ?? "").trim(), width, height, rgba };
    }), selector);
    const images = decoded.map(({ position, label, width, height, rgba }) => ({ position, label, ...measureThumbnail(width, height, rgba) }));
    evidence.images = images;
    await pane.shot(`thumbnail-${language}`);
    pass = images.every((image, i) => compareThumbnail(image, reference.pages[i]));
    evidence.phase = pass ? 'complete' : 'comparison-failed';
  } catch (error) {
    evidence.error = String(error);
    evidence.dom = await pane.page.evaluate(() => {
      const roots = [...document.querySelectorAll('[data-ui-node-key="pdf-thumbnails"]')];
      return { roots: roots.length, items: roots.flatMap(root => [...root.querySelectorAll('[role="treeitem"], [data-tree-window-row]')].slice(0, 12).map(row => ({ role: row.getAttribute('role'), position: row.getAttribute('aria-posinset'), key: row.getAttribute('data-ui-node-key'), windowRow: row.hasAttribute('data-tree-window-row'), text: (row.textContent ?? '').trim().slice(0, 120), images: [...row.querySelectorAll('img')].map(image => ({ complete: image.complete, width: image.naturalWidth, height: image.naturalHeight, alt: image.alt })) }))), totalImages: roots.reduce((count, root) => count + root.querySelectorAll('img').length, 0), imageAttributes: roots.flatMap(root => [...root.querySelectorAll('img')].slice(0, 12).map(image => ({ id: image.id, key: image.getAttribute('data-ui-node-key'), node: image.getAttribute('data-ui-node-id'), width: image.naturalWidth, height: image.naturalHeight, complete: image.complete }))) };
    }).catch(error => ({ error: String(error) }));
    try { await pane.shot(`thumbnail-${language}-failure`); } catch (shotError) { evidence.screenshotError = String(shotError); }
  }
  finally {
    verdicts.push({ step: `${language}: decoded thumbnails match the independent PDF raster`, pass, evidence });
    try { await pane.verifyOfficialEditor?.(); }
    finally {
      try { consoleVerdict(`${language} thumbnails`, pane); } finally { await pane.close(); }
    }
  }
}

await runSteps(['en', 'de'], { en: browser => run(browser, 'en'), de: browser => run(browser, 'de') });
