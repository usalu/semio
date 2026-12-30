const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const port = process.env.STAFFAGE_PROBE_PORT || '18777';
(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  try {
    for (const tab of ['section', 'plan']) for (const count of [10, 50, 100]) {
      const context = await browser.newContext({ viewport: { width: 390, height: 844 }, reducedMotion: 'no-preference', locale: 'en-US' });
      const page = await context.newPage(); page.setDefaultTimeout(45000);
      const params = new URLSearchParams({ len: '100', dep: '12', tl: '12' });
      for (let i = 0; i < count; i++) params.append('p', `walking-commuter~${(i % 20) * 4 + 1}~clip.walk-cycle~~~~~~12~~~~${(i % 20) * 4 + 3},0`);
      await page.goto(`http://127.0.0.1:${port}/#/playground/${tab}?${params}`);
      const language = page.getByRole('button', { name: 'English', exact: true }); if (await language.isVisible().catch(() => false)) await language.click();
      await page.getByRole('button', { name: 'Use the linked composition' }).click();
      await page.waitForFunction((n) => document.querySelectorAll('[data-placement]').length === n, count, { timeout: 90000 });
      await page.waitForTimeout(1000);
      const transport = page.getByRole('group', { name: 'Timeline playback' });
      const play = transport.getByRole('button', { name: 'Play', exact: true }); if (await play.isVisible().catch(() => false)) await play.click(); await transport.getByRole('button', { name: 'Pause', exact: true }).waitFor();
      const measurements = await page.evaluate(() => new Promise((resolve) => {
        const first = document.querySelector('[data-placement]'); const startX = Number(first.dataset.xM);
        let count = 0, last = performance.now(), start = last, max = 0, gaps = [], mutations = 0, tasks = 0;
        const observer = new MutationObserver((items) => { mutations += items.length; });
        observer.observe(document.querySelector('[data-viewpoint]'), { attributes: true, childList: true, subtree: true });
        let perf; try { perf = new PerformanceObserver((list) => { tasks += list.getEntries().length; }); perf.observe({ type: 'longtask', buffered: false }); } catch {}
        function frame(now) { const delta = now - last; last = now; count++; gaps.push(delta); max = Math.max(max, delta); if (now - start < 3000) requestAnimationFrame(frame); else { observer.disconnect(); perf?.disconnect(); gaps.sort((a, b) => a - b); resolve({ moved: Number(first.dataset.xM) !== startX, retained: first === document.querySelector('[data-placement]'), fps: count * 1000 / (now - start), maxGapMs: max, p95GapMs: gaps[Math.floor(gaps.length * 0.95)], mutations, longTasks: tasks, dom: document.querySelectorAll('*').length, placements: document.querySelectorAll('[data-placement]').length }); } }
        requestAnimationFrame(frame);
      }));
      assert.equal(measurements.placements, count); assert.equal(measurements.moved, true); assert.equal(measurements.retained, true); console.log(JSON.stringify({ tab, n: count, ...measurements }));
      await context.close();
    }
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
