/** ⏱️ How long the heavy things take: an SVG of 2,000 shapes, one erase across a brush stroke, the union of two 1,000-node paths. */
export default async s => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), say = text => console.log(`[large] ${text}`);
  const svg = body => ({ name: "large.svg", mimeType: "image/svg+xml", buffer: Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="800" height="600">${body}</svg>`) });
  const clock = async (what, act, done) => {
    const started = Date.now();
    await act();
    for (;;) {
      const document = await s.doc().catch(error => (say(`${what}: export failed ${error.message.split("\n")[0].slice(0, 200)}`), undefined));
      if (document && done(document)) return say(`${what}: ${Date.now() - started} ms including one export`);
      if (Date.now() - started > 120000) return say(`${what}: NOT done after 120 s`);
      await sleep(250);
    }
  };
  const exported = async () => { const started = Date.now(); await s.doc(); say(`one export takes ${Date.now() - started} ms`); };
  const step = async (name, run) => { try { await s.goto(); await s.blank(); await run(); } catch (error) { say(`${name} FAILED ${error.message.split("\n")[0].slice(0, 300)}`); } await s.page.screenshot({ path: `${s.folder}/${name}.png` }).catch(() => undefined); };
  await step("erase", async () => {
    await s.tool("brush", "k");
    const [start, ...rest] = s.stroke;
    await s.page.mouse.move(...await s.at(start)); await s.page.mouse.down(); for (const p of rest) await s.page.mouse.move(...await s.at(p), { steps: 4 }); await s.page.mouse.up();
    await s.counts(1, null); await sleep(1000);
    const before = JSON.stringify((await s.doc()).layers);
    await exported();
    await s.tool("eraser", "e");
    await clock("erase", () => s.drag([0.68, 0.55], [0.68, 0.85]), document => JSON.stringify(document.layers) !== before);
  });
  await step("union", async () => {
    const ring = cx => `<path fill="#e0401f" d="M${Array.from({ length: 1000 }, (_, at) => { const turn = at / 1000 * 2 * Math.PI, radius = at % 2 ? 150 : 140; return `${(cx + radius * Math.cos(turn)).toFixed(3)} ${(300 + radius * Math.sin(turn)).toFixed(3)}`; }).join("L")}Z"/>`;
    await clock("import two 1,000-node paths", () => s.importFile("importDocument", svg(ring(320) + ring(440))), document => document.layers.length > 1);
    await s.key("Meta+a"); await sleep(1000);
    await clock("union", async () => { await s.press("boolean.union", "boolean_union"); await s.press("boolean.apply", "boolean_apply"); }, document => document.layers.some(layer => layer.kind === "boolean"));
    const id = (await s.doc()).layers.find(layer => layer.kind === "boolean").id;
    await s.pick(id);
    await clock("flatten the union", () => s.press("flattenBoolean", "flatten_boolean"), document => document.layers.some(layer => layer.kind === "path") && !document.layers.some(layer => layer.kind === "boolean"));
  });
  await step("svg-2000", async () => {
    const body = Array.from({ length: 2000 }, (_, at) => `<rect x="${(at % 50) * 16}" y="${Math.floor(at / 50) * 15}" width="12" height="11" fill="#2d6cdf"/>`).join("");
    const count = document => { let n = 0; const walk = layers => { for (const layer of layers ?? []) { if (layer.kind === "group") walk(layer.children); else if (layer.id !== "initial-layer") n++; } }; walk(document.layers); return n; };
    await clock("import 2,000 shapes", () => s.importFile("importDocument", svg(body)), document => count(document) === 2000);
    await clock("undo of the import", () => s.key("Meta+z"), document => count(document) === 0);
    await clock("redo of the import", () => s.key("Meta+Shift+z"), document => count(document) === 2000);
    await s.page.reload({ waitUntil: "domcontentloaded" }); await s.ready(); await sleep(3000);
    say(`after reload: ${count(await s.doc())} shapes`);
  });
};
