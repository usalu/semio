const { chromium, webkit } = require('playwright');
const assert = require('node:assert/strict');
const origin = process.argv[2] || process.env.STAFFAGE_PROBE_ORIGIN || 'http://127.0.0.1:18798';
(async () => {
  for (const [engine, options] of [[chromium, { channel: 'chrome' }], [webkit, {}]]) {
    const browser = await engine.launch({ ...options, headless: true });
    try {
      for (const viewport of [{ width: 390, height: 844 }, { width: 768, height: 1024 }]) {
        const page = await browser.newPage({ viewport, hasTouch: true, isMobile: true });
        try {
          await page.goto(`${origin}/#/playground?p=walking-commuter~1.5&p=cyclist~1.5`);
          await page.getByRole('button', { name: 'Use the linked composition' }).click();
          const first = page.locator('[data-placement="url-0"]:visible').first();
          const second = page.locator('[data-placement="url-1"]:visible').first();
          await first.waitFor(); await second.waitFor();
          await first.scrollIntoViewIfNeeded();
          const a = await first.boundingBox(), b = await second.boundingBox();
          assert(a && b && a.width >= 44 && a.height >= 44 && b.width >= 44 && b.height >= 44);
          const aw = Number(await first.getAttribute("data-hit-width")), bw = Number(await second.getAttribute("data-hit-width"));
          const ah = Number(await first.getAttribute("data-hit-height")), bh = Number(await second.getAttribute("data-hit-height"));
          const x = (Math.max(a.x,b.x)+Math.min(a.x+aw,b.x+bw))/2;
          const y = (Math.max(a.y,b.y)+Math.min(a.y+ah,b.y+bh))/2;
          assert(x >= 0 && x < viewport.width && y >= 0 && y < viewport.height);
          const uniqueX = (Math.max(a.x + aw + 1, b.x + 1) + Math.min(a.x + a.width - 1, b.x + bw - 1)) / 2;
          assert(uniqueX > a.x + aw && uniqueX < b.x + bw);
          await page.touchscreen.tap(uniqueX, y);
          await page.waitForFunction(() => document.querySelector('[data-placement="url-1"]')?.getAttribute('aria-pressed') === 'true');
          assert.equal(await page.getByRole('menu', { name: 'Choose a placement' }).count(), 0);
          await page.touchscreen.tap(x,y);
          const menu = page.getByRole('menu', { name: 'Choose a placement' });
          await menu.waitFor({ timeout: 5000 });
          assert.equal(await menu.getByRole('menuitem').count(), 2);
          for (const item of await menu.getByRole('menuitem').all()) { const box = await item.boundingBox(); assert(box && box.width >= 44 && box.height >= 44); }
          await page.keyboard.press('Escape');
          assert.equal(await menu.count(), 0);
          await page.touchscreen.tap(x,y);
          await menu.waitFor();
          await menu.getByRole('menuitem', { name: /Walking Commuter/ }).click();
          await first.waitFor({ state: 'visible' });
          assert.equal(await first.getAttribute('aria-pressed'), 'true');
          assert.equal(await first.evaluate(e => e === document.activeElement), true);
          const original = Number(await first.getAttribute('data-x-m'));
          const other = Number(await second.getAttribute('data-x-m'));
          await page.evaluate(({ x, y }) => {
            const element = document.elementFromPoint(x, y);
            const capture = HTMLElement.prototype.setPointerCapture;
            const has = HTMLElement.prototype.hasPointerCapture;
            const release = HTMLElement.prototype.releasePointerCapture;
            HTMLElement.prototype.setPointerCapture = () => {}; HTMLElement.prototype.hasPointerCapture = () => false; HTMLElement.prototype.releasePointerCapture = () => {};
            for (const [type, px] of [['pointerdown', x], ['pointermove', x + 20], ['pointerup', x + 20]]) element.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerType: 'touch', pointerId: 71, isPrimary: true, button: 0, buttons: type === 'pointerup' ? 0 : 1, clientX: px, clientY: y }));
            HTMLElement.prototype.setPointerCapture = capture; HTMLElement.prototype.hasPointerCapture = has; HTMLElement.prototype.releasePointerCapture = release;
          }, { x, y });
          await page.waitForFunction(value => Number(document.querySelector('[data-placement="url-0"]').getAttribute('data-x-m')) !== value, original, { timeout: 5000 });
          assert.equal(Number(await second.getAttribute('data-x-m')), other);
          const afterDrag = Number(await first.getAttribute('data-x-m'));
          await page.evaluate(({ x, y }) => {
            const element = document.elementFromPoint(x, y);
            const originalCapture = HTMLElement.prototype.setPointerCapture;
            const originalHas = HTMLElement.prototype.hasPointerCapture;
            const originalRelease = HTMLElement.prototype.releasePointerCapture;
            HTMLElement.prototype.setPointerCapture = () => {};
            HTMLElement.prototype.hasPointerCapture = () => false;
            HTMLElement.prototype.releasePointerCapture = () => {};
            const send = (type, id, px, py) => element.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerType: 'touch', pointerId: id, isPrimary: id === 51, button: 0, buttons: type === 'pointerup' || type === 'pointercancel' ? 0 : 1, clientX: px, clientY: py }));
            send('pointerdown', 51, x, y); send('pointercancel', 51, x, y);
            send('pointerdown', 51, x, y); send('pointerdown', 52, x + 5, y + 5); send('pointermove', 51, x + 18, y); send('pointerup', 51, x + 18, y); send('pointerup', 52, x + 5, y + 5);
            HTMLElement.prototype.setPointerCapture = originalCapture;
            HTMLElement.prototype.hasPointerCapture = originalHas;
            HTMLElement.prototype.releasePointerCapture = originalRelease;
          }, { x, y });
          await page.waitForTimeout(100);
          assert.equal(Number(await first.getAttribute('data-x-m')), afterDrag);
          assert.equal(Number(await second.getAttribute('data-x-m')), other);
          assert.equal(await menu.count(), 0);
          await second.focus(); await page.keyboard.press('Enter');
          assert.equal(await second.getAttribute('aria-pressed'), 'true');
          assert.equal(await menu.count(), 0);
          await page.keyboard.press('Shift+F10');
          await page.getByRole('menu', { name: 'Placement actions' }).waitFor();
          await page.keyboard.press('Escape');
          console.log(`${engine.name()} ${viewport.width}: hit, chooser, cancel, pinch, drag and keyboard passed`);
        } finally { await page.close(); }
      }
    } finally { await browser.close(); }
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
