/** 🔬️ Is "the export never comes" one lost completion? WAY=drag|fill-press|both|sideways; DIAG=1 arms SEMIO_RUNTIME_DIAGNOSTICS and keeps the whole console. */
export default async (s, { a, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const { writeFileSync } = await import("node:fs");
  const way = process.env.WAY ?? "drag", console_ = [], start = performance.now();
  const at = () => ((performance.now() - start) / 1000).toFixed(1);
  s.page.on("console", message => console_.push(`${at()}s ${message.type()} ${message.text()}`.slice(0, 2000)));
  if (process.env.DIAG) {
    await s.page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
    await s.goto(); await s.blank(); await s.panel("inspection"); await s.panel("artifact");
  }
  const [[x0, y0], [x1, y1]] = a, id = await s.shape(a), middle = [x0, (y0 + y1) / 2];
  await s.pick(id); await s.tool("selectDirect", "v"); await sleep(1500);
  let acted = performance.now();
  if (way === "fill-press" || way === "both") {
    await s.choose("fill.type", s.term("fill_linear"), "fill_type");
    acted = performance.now();
    if (way === "fill-press") await s.click([(x0 + x1) / 2, (y0 + y1) / 2]);
  }
  if (way === "drag" || way === "both") { await s.drag(middle, [x0, y0]); acted = performance.now(); }
  if (way === "sideways") { await s.drag(middle, [x0 - 0.08, (y0 + y1) / 2]); acted = performance.now(); }
  const since = () => ((performance.now() - acted) / 1000).toFixed(1);
  let came = "never";
  try {
    const form = await s.form("exportDocument", "transfer");
    await form.arg("format").click();
    await s.page.getByRole("option", { name: "JSON", exact: true }).click();
    const [download] = await Promise.all([s.page.waitForEvent("download", { timeout: 100000 }), form.execute.click()]);
    came = `${since()} s after the last gesture`;
    const { readFileSync } = await import("node:fs");
    const document = JSON.parse(readFileSync(await download.path(), "utf8"));
    console.log(`[resize] ${way} layers`, JSON.stringify(all(document).map(l => [l.kind, l.transform, l.attributes?.fill?.kind])).slice(0, 300));
  } catch (error) { came = `not within ${since()} s (${error.message.split("\n")[0].slice(0, 120)})`; await s.page.screenshot({ path: `${s.folder}/no-export.png` }); }
  const held = console_.filter(line => /command stalled|completion-unconfirmed|refused|trapped/.test(line));
  console.log(`[resize] ${way} export ${came}; held: ${held.slice(0, 4).join(" || ").slice(0, 900) || "nothing said"}`);
  writeFileSync(`${s.folder}/console-${way}.txt`, console_.join("\n"));
};
