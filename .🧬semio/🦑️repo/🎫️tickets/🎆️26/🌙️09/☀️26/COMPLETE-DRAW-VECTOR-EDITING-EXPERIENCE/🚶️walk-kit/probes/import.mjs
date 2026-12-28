/** 🔬️ Every way a picture gets into a drawing: command, drag and drop, paste; SVG import beside it. WAY selects one. */
export default async (s, { fixture }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), way = process.env.WAY;
  const say = (...x) => console.log(`[import ${way}]`, ...x);
  const b64 = await s.page.evaluate(() => { const c = document.createElement("canvas"); c.width = 40; c.height = 30; const g = c.getContext("2d"); g.fillStyle = "#e0401f"; g.fillRect(0, 0, 40, 30); return c.toDataURL("image/png").split(",")[1]; });
  const png = { name: "journey.png", mimeType: "image/png", buffer: Buffer.from(b64, "base64") };
  let chosen = 0;
  const errors = () => s.consoleErrors.filter(e => !/404/.test(e));
  const choose = file => s.page.waitForEvent("filechooser", { timeout: 20000 }).then(async c => { chosen++; say("file picker opened, accept=", await c.element().getAttribute("accept")); await c.setFiles(file); }, () => say("no file picker within 20 s"));
  const press = async (event) => s.surface.evaluate((host, { event, b64 }) => {
    const canvas = host.querySelector("canvas"), r = canvas.getBoundingClientRect(), bytes = Uint8Array.from(atob(b64), c => c.charCodeAt(0));
    const data = new DataTransfer(); data.items.add(new File([bytes], "journey.png", { type: "image/png" }));
    const point = { bubbles: true, cancelable: true, clientX: r.x + r.width * 0.4, clientY: r.y + r.height * 0.4 };
    if (event === "paste") { const e = new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }); return { pasteTaken: !host.dispatchEvent(e) }; }
    return Object.fromEntries(["dragenter", "dragover", "drop"].map(type => [type, !canvas.dispatchEvent(new DragEvent(type, { ...point, dataTransfer: data }))]));
  }, { event, b64 });
  const before = (await s.doc()).layers.length;
  if (way === "command") {
    const form = await s.form("addLayer", "document");
    await form.arg("kind").click();
    await s.page.getByRole("option", { name: s.term("kind_image"), exact: true }).click();
    const waiting = choose(png); await form.execute.click(); say("executed addLayer kind image"); await waiting;
  } else if (way === "drop") { say("drop prevented:", JSON.stringify(await press("drop"))); }
  else if (way === "paste") {
    await s.page.evaluate(async b64 => { const bytes = Uint8Array.from(atob(b64), c => c.charCodeAt(0)); await navigator.clipboard.write([new ClipboardItem({ "image/png": new Blob([bytes], { type: "image/png" }) })]); }, b64);
    await s.key("Meta+v"); say("pressed Cmd+V");
  } else if (way === "document" || way === "svg") {
    const file = way === "svg" ? { name: "journey.svg", mimeType: "image/svg+xml", buffer: Buffer.from(fixture.svg) } : png;
    const row = await s.command("importDocument", "transfer");
    const waiting = choose(file); await row.click(); await waiting;
  }
  await sleep(8000);
  await s.page.screenshot({ path: `${s.folder}/${way}.png` });
  say("console:", errors().slice(0, 6).map(e => e.slice(0, 500)).join(" || ") || "none");
  const d = await s.doc();
  say(`layers ${before} -> ${d.layers.length}`, d.layers.map(l => l.kind).join(","), "assets", Object.keys(d.assets ?? {}).length);
};
