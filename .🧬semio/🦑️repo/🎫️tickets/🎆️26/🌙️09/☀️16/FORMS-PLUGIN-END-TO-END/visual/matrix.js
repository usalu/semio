const fs = await import('node:fs');
const root = '/Users/ueli/Documents/semio/';
const styles = fs.readFileSync(root + '🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css', 'utf8');
const css = styles.slice(styles.indexOf('/* #region 📱️Forms on phones')) + fs.readFileSync(root + '✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📨️responses/🎨️.css', 'utf8');
state.style = async (on) => page.evaluate(([c, on]) => { let s = document.getElementById('visual-css'); if (!s) { s = document.createElement('style'); s.id = 'visual-css'; document.head.appendChild(s); } s.textContent = on ? c : ''; }, [css, on]);
state.mode = async (id) => { await page.setViewportSize({ width: 1440, height: 900 }); await page.waitForTimeout(800); await page.locator(`[id="playground.navbar.modes.${id}"]`).click(); await page.waitForTimeout(3500); };
state.both = async (name, widths = [1440, 1024, 768, 375, 320], tab) => {
  const report = [];
  for (const width of widths) {
    await page.setViewportSize({ width, height: width < 500 ? 740 : 900 });
    await page.waitForTimeout(900);
    if (tab && width <= 768) { await page.locator('[role=tab]').filter({ hasText: tab }).first().click({ timeout: 3000 }).catch(() => {}); await page.waitForTimeout(900); }
    for (const [dir, on] of [['before', false], ['after', true]]) {
      await state.style(on); await page.waitForTimeout(500);
      await page.screenshot({ path: `pictures/${dir}/${name}-${width}.png` });
    }
    report.push([width, await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)]);
  }
  return report;
};
state.setup = async (locale, scheme) => {
  await state.open(locale, scheme, 1440, 900); await state.ready();
  await page.getByRole('button', { name: /^(Catalogue|Katalog)$/ }).first().click(); await page.waitForTimeout(2000);
  await page.getByRole('treeitem', { name: /Contact|Kontakt/ }).first().click(); await page.waitForTimeout(3000);
  await page.getByRole('treeitem', { name: /Replace with Template|Vorlage|ersetzen/ }).first().click(); await page.waitForTimeout(6000);
  await page.getByRole('button', { name: /^(Catalogue|Katalog)$/ }).first().click(); await page.waitForTimeout(1500);
  return page.evaluate(() => document.querySelector('[role=form]')?.innerText.slice(0, 300));
};
