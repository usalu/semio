/** 🔬️ File > New document after one rectangle: does it start, and what is said. PAUSE=ms between the drawing and the menu. */
export default async (s, { a }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  await s.page.setViewportSize({ width: 2400, height: 1000 });
  await s.shape(a); await s.tool("shapeEllipse", "o"); await s.drag([0.55, 0.3], [0.7, 0.5]); await sleep(3000);
  const way = process.env.WAY ?? "none";
  for (const format of { json: ["JSON"], svg: ["SVG"], png: ["PNG"], wait: ["JSON", "SVG"], both: ["JSON", "SVG"] }[way] ?? []) await s.download(format, `a.${format.toLowerCase()}`);
  await sleep(way === "wait" ? 30000 : 3000);
  for (const name of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${name}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${name}"]`).first().click();
  await s.page.getByText("File", { exact: true }).first().click();
  await s.page.getByRole("menuitem", { name: /^New document$/ }).first().click();
  await sleep(12000);
  await s.page.screenshot({ path: `${s.folder}/after.png` });
  const said = (await s.page.locator('[role="alert"],[role="status"]:not([data-semio-announcer]), [data-semio-document-library] p').allInnerTexts()).map(t => t.replace(/\s+/g, " ").trim()).filter(Boolean);
  console.log(`[newdoc] ${way}`, (await s.page.locator("[data-semio-document-library]").count()) ? "FAILED" : "ok", "said", said.join(" | ").slice(0, 400), "warnings", s.warnings.filter(w => /refused|stalled|unconfirmed/.test(w)).join(" || ").slice(0, 500));
};
