/** 🔬️ Names and number of the selection right after a command that makes a layer, 2 s later, and what the opposite command then does. */
export default async (s, { a, b, mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const seen = async () => s.page.evaluate(() => {
    const rows = [...document.querySelectorAll('[role="treeitem"][id^="panel:framework.panel.artifact/"]')];
    const name = row => (row.querySelector('[data-slot="tree-item-label"]')?.textContent || row.textContent).replace(/\s+/g, " ").trim().slice(0, 30);
    const status = document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent?.replace(/\s+/g, " ").trim();
    return `rows [${rows.map(name).join(", ")}] selected [${rows.filter(row => row.getAttribute("aria-selected") === "true").map(name).join(", ")}] status "${status}"`;
  });
  const boolean = async () => (await s.form("combineBoolean", "document")).execute.click();
  const cases = [
    ["group", () => s.key(`${mod}+g`), "ungroup", () => s.key(`${mod}+Shift+g`)],
    ["make clipping mask", () => s.key(`${mod}+Alt+g`), "release mask", () => s.key(`${mod}+Alt+Shift+g`)],
    ["union", boolean, "undo", () => s.key(`${mod}+z`)],
    ["combine paths", () => s.key(`${mod}+k`), "release compound", () => s.key(`${mod}+Alt+Shift+k`)],
  ];
  for (const [what, make, back, undo] of cases.filter(entry => !process.env.MADE || entry[0] === process.env.MADE)) {
    try {
      await s.goto(); await s.blank(); await s.panel("artifact");
      await s.shape(a); await s.shape(b); await s.key(`${mod}+a`); await sleep(2000);
      console.log(`[made] ${what}: before`, await seen());
      const mark = s.warnings.length;
      await make(); await sleep(150); console.log(`[made] ${what}: right after`, await seen());
      await sleep(2000); console.log(`[made] ${what}: 2 s later`, await seen());
      await undo(); await sleep(2500); console.log(`[made] ${what}: ${back} then`, await seen(), "|", s.warnings.slice(mark).filter(w => /refused|fault|Select/i.test(w) && !/setCamera/.test(w)).join(" / ").slice(0, 300));
      await s.page.screenshot({ path: `${s.folder}/${what.replace(/ /g, "-")}.png` });
    } catch (error) { console.log(`[made] ${what}: probe stopped: ${String(error.message).split("\n")[0]}`); }
  }
};
