/** 🔬️ Select all, group, ungroup on a fresh and on a new document: what is selected, what is refused. */
export default async (s, { a, b, mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const status = async () => { const e = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]'); if (!await e.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); await sleep(800); return (await e.innerText()).replace(/\s+/g, " "); };
  const kinds = async () => (await s.doc()).layers.map(l => `${l.kind}${l.children ? `[${l.children.length}]` : ""}`).join(" ");
  for (const where of ["first document", "after New document"]) {
    if (where !== "first document") {
      await s.page.setViewportSize({ width: 2400, height: 1000 });
      for (const name of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${name}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${name}"]`).first().click();
      await s.page.getByText("File", { exact: true }).first().click(); await s.page.getByRole("menuitem", { name: /^New document$/ }).first().click(); await sleep(10000);
    }
    await s.shape(a); await s.shape(b); await s.key(`${mod}+a`); console.log(`[group] ${where}: select all`, await status());
    await s.key(`${mod}+g`); await sleep(3000); console.log(`[group] ${where}: after Cmd+G`, await status(), "|", await kinds());
    await s.key(`${mod}+Shift+g`); await sleep(3000); console.log(`[group] ${where}: after Cmd+Shift+G`, await status(), "|", await kinds(), s.warnings.filter(w => /refused/.test(w) && !/setCamera/.test(w)).slice(-2).join(" || ").slice(0, 300));
    await s.page.screenshot({ path: `${s.folder}/${where.replace(/ /g, "-")}.png` });
  }
};
