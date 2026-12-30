import type {Browser} from 'playwright';
import {join} from 'node:path';
import {python} from './command-python.ts';
import {windowPanel} from './sweep-attachments-draft.ts';
import {consoleVerdict, out, runSteps, session, verdicts} from './journey-kit.ts';

import {formReviewLabel, labelPositions as sample} from './pdf-label-scope-evidence.mjs';
const step = (locale: string) => locale + ': logical labels and figure stream scope';

function fixture(generator: string, file: string, ...args: string[]) {
  const result = Bun.spawnSync([...python, join(import.meta.dir, generator), file, ...args], {stdout: 'pipe', stderr: 'pipe'});
  if (result.exitCode !== 0) throw Error(result.stderr.toString().slice(-1200));
  return JSON.parse(result.stdout.toString().trimEnd().split('\n').at(-1)!);
}

async function run(browser: Browser, locale: 'en' | 'de') {
  const pane = await session(browser, locale === 'en' ? 'en-US' : 'de-DE', 'label-scope-' + locale);
  const evidence: Record<string, unknown> = {phase: 'fixtures'};
  try {
    const labels = join(out, 'page-labels-' + locale + '.pdf'), scope = join(out, 'image-scope-' + locale + '.pdf');
    const pageLabels = fixture('thumbnail-page-label-oracle.py', labels, '--malformed-indices');
    evidence.labels = pageLabels;
    evidence.scope = fixture('form-mcr-scope-fixture.py', scope);
    const duplicate = join(out, 'image-scope-duplicate-' + locale + '.pdf');
    evidence.duplicate = fixture('pdf-label-scope-duplicate.py', scope, duplicate);
    const opened = await pane.open(labels, 180000);
    if (!opened.notice.startsWith('shell.documentTransfer.file-opened|')) throw Error(opened.notice);
    evidence.phase = 'labels';
    await pane.showTab('pdf.thumbnails');
    const root = pane.page.locator('[data-ui-node-key="pdf-thumbnails"]').first();
    await root.waitFor({state: 'visible', timeout: 50000});
    const rows = root.locator('[data-tree-window-row]');
    const box = await root.boundingBox();
    if (!box) throw Error('thumbnail viewport unavailable');
    await pane.page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    const observed = new Map<number, string>();
    for (let turn = 0; turn < 120; turn++) {
      for (const row of await rows.all()) {
        const pos = Number(await row.getAttribute('aria-posinset')) - 1;
        if (sample.includes(pos) && await row.isVisible()) observed.set(pos, (await row.textContent() ?? '').trim());
      }
      if (sample.every(pos => observed.has(pos))) break;
      await pane.page.mouse.wheel(0, 100);
      await pane.page.waitForTimeout(100);
    }
    const labelHeading = locale === 'en' ? 'Page label' : 'Seitenbezeichnung';
    for (const position of sample) {
      const row = observed.get(position);
      if (!row?.startsWith((locale === 'en' ? 'Page ' : 'Seite ') + (position + 1) + ' / 20') ||
          !row.includes(' · ' + labelHeading + ' ' + pageLabels.labels[position])) throw Error('wrong label at ' + position);
    }
    evidence.labelRows = [...observed].sort((a,b) => a[0] - b[0]);
    const scopeOpened = await pane.open(scope, 180000);
    if (!scopeOpened.notice.startsWith('shell.documentTransfer.file-opened|')) throw Error(scopeOpened.notice);
    evidence.phase = 'image scope';
    const panel = await windowPanel(pane, 'pdf.accessibility', locale === 'en' ? 'Accessibility' : 'Barrierefreiheit');
    const match = (key: string) => panel.locator('[data-ui-node-key="' + key + '"], [id$="/' + key + '"]').first();
    const alternative = match('pdf-accessibility-figure-0-alternative').locator('input,textarea').first();
    await alternative.waitFor({state:'visible', timeout: 30000});
    evidence.alternative = await alternative.inputValue();
    if (evidence.alternative !== 'Reusable blue and next-page green') throw Error('scope fixture Figure absent');
    const uncovered = match('pdf-accessibility-images-0');
    await uncovered.waitFor({state:'visible', timeout: 30000});
    evidence.uncovered = (await uncovered.textContent() ?? '').trim();
    if (evidence.uncovered !== (locale === 'en' ? 'Images without a figure tag on page 1: 1' : 'Bilder ohne Abbildungs-Tag auf Seite 1: 1') ||
        await match('pdf-accessibility-images-1').count()) throw Error('page and Form marks were conflated');
    evidence.secondPageCovered = true;
    const formReview = match('pdf-accessibility-forms-unchecked');
    await formReview.waitFor({state:'visible', timeout:30000});
    evidence.formReview = (await formReview.textContent() ?? '').trim();
    if (evidence.formReview !== formReviewLabel(locale)) throw Error('missing form scope notice');
    await pane.shot(locale + '-image-scope');
    const duplicateOpened = await pane.open(duplicate, 180000);
    if (!duplicateOpened.notice.startsWith('shell.documentTransfer.file-opened|')) throw Error(duplicateOpened.notice);
    evidence.phase = 'duplicate page structure keys';
    const duplicatePanel = await windowPanel(pane, 'pdf.accessibility', locale === 'en' ? 'Accessibility' : 'Barrierefreiheit');
    const dup = (key: string) => duplicatePanel.locator('[data-ui-node-key="' + key + '"], [id$="/' + key + '"]').first();
    const dupAlternative = dup('pdf-accessibility-figure-0-alternative').locator('input,textarea').first();
    await dupAlternative.waitFor({state:'visible', timeout:30000});
    evidence.duplicateAlternative = await dupAlternative.inputValue();
    if (evidence.duplicateAlternative !== 'Reusable blue and next-page green') throw Error('duplicate fixture Figure absent');
    const findings = [];
    for (let page = 0; page < 2; page++) {
      const finding = dup('pdf-accessibility-images-' + page);
      await finding.waitFor({state:'visible', timeout:30000});
      const value = (await finding.textContent() ?? '').trim();
      const expected = locale === 'en' ? 'Images without a figure tag on page ' + (page + 1) + ': 1' : 'Bilder ohne Abbildungs-Tag auf Seite ' + (page + 1) + ': 1';
      if (value !== expected) throw Error('missing duplicate-key page finding ' + (page + 1));
      findings.push(value);
    }
    evidence.duplicateFindings = findings;
    await pane.shot(locale + '-image-scope-duplicate');
    evidence.phase = 'complete';
  } catch (error) {
    evidence.error = String(error).slice(0, 1200);
  } finally {
    verdicts.push({step: step(locale), pass: evidence.phase === 'complete', evidence});
    try { await pane.verifyOfficialEditor?.(); }
    finally { try { consoleVerdict(locale + ' label scope', pane); } finally { await pane.close(); } }
  }
}

await runSteps(['en','de'], {en: browser => run(browser,'en'), de: browser => run(browser,'de')});
