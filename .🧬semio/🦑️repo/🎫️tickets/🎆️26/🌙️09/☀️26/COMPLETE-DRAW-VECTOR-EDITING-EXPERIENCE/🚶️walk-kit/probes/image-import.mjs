/** 🖼️ Every way a picture gets in: WAYS of picker, drop, paste times CASES of small, alpha, broken, type, several, photo, each on a blank drawing with undo, redo, reload and exports; run with `acceptance.mjs --probe <this> --journey probe`. A failed case is logged and the next one runs. */
import assert from "node:assert/strict";

const one = async (s, way, which) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const files = await s.page.evaluate(which => {
    const picture = (width, height, mime, alpha) => {
      const canvas = document.createElement("canvas"); canvas.width = width; canvas.height = height;
      const paint = canvas.getContext("2d"); paint.fillStyle = alpha ? "rgba(224,64,31,0.5)" : "#e0401f"; paint.fillRect(0, 0, width / 2, height);
      return canvas.toDataURL(mime).split(",")[1];
    };
    const turned = base64 => {
      const exif = [0xff, 0xe1, 0, 34, 0x45, 0x78, 0x69, 0x66, 0, 0, 0x49, 0x49, 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0];
      const bytes = [...atob(base64)].map(c => c.charCodeAt(0));
      bytes.splice(2, 0, ...exif);
      let binary = ""; for (let at = 0; at < bytes.length; at += 8192) binary += String.fromCharCode(...bytes.slice(at, at + 8192));
      return btoa(binary);
    };
    if (which === "photo") return [{ name: "photo.jpg", type: "image/jpeg", base64: turned(picture(4000, 3000, "image/jpeg")), size: [3000, 4000] }];
    if (which === "alpha") return [{ name: "glass.png", type: "image/png", base64: picture(64, 48, "image/png", true), size: [64, 48] }];
    if (which === "broken") return [{ name: "broken.png", type: "image/png", base64: picture(64, 48, "image/png").slice(0, 80) }];
    if (which === "type") return [{ name: "notes.gif", type: "image/gif", base64: btoa("GIF89a not a picture") }];
    if (which === "bigpng" || which === "bigjpg") {
      const [side, mime, name] = which === "bigpng" ? [1280, "image/png", "big.png"] : [2400, "image/jpeg", "big.jpg"];
      const canvas = document.createElement("canvas"); canvas.width = canvas.height = side;
      const paint = canvas.getContext("2d"), noise = paint.createImageData(side, side);
      for (let at = 0; at < noise.data.length; at++) noise.data[at] = at % 4 === 3 ? 255 : Math.random() * 256;
      paint.putImageData(noise, 0, 0);
      return [{ name, type: mime, base64: canvas.toDataURL(mime, 0.95).split(",")[1], size: [side, side] }];
    }
    const small = { name: "small.png", type: "image/png", base64: picture(40, 30, "image/png"), size: [40, 30] };
    return which === "several" ? [small, { ...small, name: "second.png" }, { ...small, name: "third.png" }] : [small];
  }, which);
  const held = (await s.doc()).layers.map(layer => layer.id), before = held.length, started = Date.now();
  const expected = files.every(file => file.size) ? files.length : 0;
  if (way === "picker") {
    const form = await s.form("addLayer", "document");
    await form.arg("kind").click();
    await s.page.getByRole("option", { name: s.term("kind_image"), exact: true }).click();
    const chooser = s.page.waitForEvent("filechooser");
    await form.execute.click();
    const opened = await chooser, given = files.map(file => ({ name: file.name, mimeType: file.type, buffer: Buffer.from(file.base64, "base64") }));
    s.multiple = opened.isMultiple();
    await opened.setFiles(s.multiple ? given : given[0]);
  } else if (way === "paste") {
    await s.page.evaluate(async file => { const bytes = Uint8Array.from(atob(file.base64), c => c.charCodeAt(0)); await navigator.clipboard.write([new ClipboardItem({ "image/png": new Blob([bytes], { type: "image/png" }) })]); }, files[0]);
    await s.key(process.platform === "darwin" ? "Meta+v" : "Control+v");
  } else await s.surface.evaluate((host, { files, way }) => {
    const data = new DataTransfer();
    for (const file of files) data.items.add(new File([Uint8Array.from(atob(file.base64), c => c.charCodeAt(0))], file.name, { type: file.type }));
    if (way === "paste") return void host.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
    const canvas = host.querySelector("canvas"), r = canvas.getBoundingClientRect();
    for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, clientX: r.x + r.width * 0.4, clientY: r.y + r.height * 0.4, dataTransfer: data }));
  }, { files, way });
  const wanted = way === "paste" || way === "picker" && !s.multiple ? Math.min(expected, 1) : expected;
  if (which === "several") s.say(`picker multiple=${s.multiple ?? "n/a"}`);
  if (wanted === 0) {
    const seen = new Set();
    for (let turn = 0; turn < 20; turn++) {
      for (const text of await s.page.locator('[role="status"],[role="alert"],[data-sonner-toast],[data-slot*="toast"],[data-slot*="notification"]').allInnerTexts().catch(() => [])) if (text.trim()) seen.add(text.trim());
      if (turn === 3) await s.page.screenshot({ path: `${s.folder}/refusal-${way}-${which}.png` });
      await sleep(250);
    }
    const told = [...seen].join(" | ");
    s.say(`refusal shown: ${told.replace(/\s+/g, " ").slice(0, 300)}`);
    assert.equal((await s.doc()).layers.length, before, "a refused file adds no layer");
    await s.shape([[0.25, 0.25], [0.33, 0.35]]);
    s.say("draw goes on after the refusal");
    return;
  }
  await s.counts(before + wanted, null);
  s.say(`${wanted} image layer(s) after ${Date.now() - started} ms`);
  await s.page.screenshot({ path: `${s.folder}/${way}-${which}.png` });
  const after = await s.doc();
  const images = after.layers.filter(layer => layer.kind === "image" && !held.includes(layer.id));
  s.say(`sizes ${JSON.stringify(images.map(layer => [Number(layer.width), Number(layer.height)]))}`);
  assert.deepEqual(images.map(layer => [Number(layer.width), Number(layer.height)]), files.slice(0, wanted).map(file => file.size));
  for (let step = 0; step < wanted; step++) await s.key("Meta+z");
  await s.expect("undo removes the pictures", document => document.layers.length === before);
  for (let step = 0; step < wanted; step++) await s.key("Meta+Shift+z");
  await s.expect("redo restores them", document => document.layers.length === before + wanted);
  s.say(`file bytes ${files.map(file => Math.round(file.base64.length * 3 / 4)).join(",")}`);
  await s.shape([[0.62, 0.68], [0.74, 0.8]]);
  await s.expect("a shape drawn beside the picture", document => document.layers.length === before + wanted + 1);
  s.say("drew beside the picture");
  await s.key("Meta+z");
  await s.expect("undo takes the shape only", document => document.layers.length === before + wanted);
  if (process.env.QUICK) return;
  for (const [format, name, head] of [["PNG", "out.png", "\x89PNG"], ["SVG", "out.svg", "<"], ["PDF", "out.pdf", "%PDF"]]) {
    const started = Date.now(), bytes = await s.download(format, name);
    assert(bytes.toString("latin1").startsWith(head), `${format} export starts wrong`);
    if (format === "SVG") assert(bytes.toString("utf8").includes("data:image/png"), "the SVG export carries the picture");
    s.say(`${format} export ${bytes.length} bytes in ${Date.now() - started} ms`);
  }
  await s.page.reload({ waitUntil: "domcontentloaded" }); await s.ready(); await sleep(3000);
  s.say(`after reload: ${(await s.doc()).layers.filter(layer => layer.kind === "image").length} of ${wanted} image layer(s)`);
};

export default async s => {
  const list = (name, all) => (process.env[name] ?? all).split(",");
  const failed = [];
  for (const which of list("CASES", "small,alpha,broken,type,several,photo")) for (const way of list("WAYS", "drop,paste,picker")) {
    s.say = text => console.log(`[${way} ${which}] ${text}`);
    s.multiple = undefined;
    const errors = s.consoleErrors.length;
    try { await s.goto(); await s.blank(); if ((await s.doc()).layers.length) { await s.key(process.platform === "darwin" ? "Meta+a" : "Control+a"); await s.key("Delete"); await s.counts(0, null); } await one(s, way, which); s.say("ok"); }
    catch (error) {
      failed.push(`${way} ${which}`);
      s.say(`FAILED ${error.message.split("\n")[0].slice(0, 400)}`);
      await s.page.screenshot({ path: `${s.folder}/failed-${way}-${which}.png` }).catch(() => undefined);
    }
    for (const line of s.consoleErrors.slice(errors, errors + 3)) s.say(`console: ${line.slice(0, 300)}`);
  }
  assert.deepEqual(failed, [], "cases that failed");
};
