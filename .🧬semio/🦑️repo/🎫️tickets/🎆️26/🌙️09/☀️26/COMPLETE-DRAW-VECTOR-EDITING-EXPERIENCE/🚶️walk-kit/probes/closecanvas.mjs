/** 🔬️ The Canvas window's own close button, then one command: does draw survive? */
export default async (s, { a }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  await s.shape(a); await sleep(3000);
  const close = s.page.getByRole("button", { name: /^(Close|Schließen)$/ }).first();
  console.log("[close] button", await close.evaluate(e => `${e.id} ${e.closest("[id]")?.id}`));
  await close.click(); await sleep(4000);
  await s.page.screenshot({ path: `${s.folder}/closed.png` });
  await s.page.locator('button[id="framework.panel.command"]').first().click().catch(() => s.page.getByRole("button", { name: /^Command/ }).first().click()); await sleep(6000);
  await s.page.screenshot({ path: `${s.folder}/after.png` });
  console.log("[close] stopped", await s.page.getByText(/Plugin Recovery|Plugin-Wiederherstellung/).isVisible(), s.consoleErrors.slice(0, 1).join("").slice(0, 200));
};
