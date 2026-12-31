(() => {
  const H = (window.__h = { picks: [], out: [], log: [] });
  const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
  for (const level of ["warn", "error"]) {
    const original = console[level].bind(console);
    console[level] = (...args) => (H.log.push(args.map(String).join(" ").slice(0, 300)), original(...args));
  }
  addEventListener("error", (event) => H.log.push("uncaught " + event.message));
  addEventListener("unhandledrejection", (event) => H.log.push("unhandled " + String(event.reason).slice(0, 200)));
  const inputClick = HTMLInputElement.prototype.click;
  HTMLInputElement.prototype.click = function () {
    if (this.type === "file" && !window.__rasterNativeChooser) return void H.picks.push(this);
    return inputClick.call(this);
  };
  const make = URL.createObjectURL.bind(URL);
  const blobs = new Map();
  URL.createObjectURL = (blob) => {
    const url = make(blob);
    blobs.set(url, blob);
    return url;
  };
  const revoke = URL.revokeObjectURL.bind(URL);
  URL.revokeObjectURL = (url) => {
    blobs.delete(url);
    revoke(url);
  };
  const anchorClick = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () {
    if (!H.nativeDownload && this.download && blobs.has(this.href)) return void H.out.push([this.download, blobs.get(this.href)]);
    return anchorClick.call(this);
  };
  const until = (H.until = async (probe, ms = 20000) => {
    const start = performance.now();
    for (;;) {
      const value = probe();
      if (value) return value;
      if (performance.now() - start > ms) return null;
      await sleep(100);
    }
  });
  /* A menu entry reads as its number, its label and then a shortcut or a description. */
  H.entryIs = (entry, label) => {
    const text = entry.trim().replace(/^\d/, "");
    return text.startsWith(label) && !/^[ A-Za-z0-9]/.test(text.slice(label.length).replace(/^…/, "").replace(/^There /, "⌘"));
  };
  const named = (selector, text) => [...document.querySelectorAll(selector)].find((e) => e.getClientRects().length && H.entryIs(e.textContent, text));
  /* A slow export answers after the next request, so an answer counts only with the format it was asked for. */
  const extensions = { PNG: "png", JPEG: "jpe?g", SVG: "svg", PDF: "pdf", WebP: "webp", TIFF: "tiff?", BMP: "bmp", GIF: "gif", JSON: "json" };
  H.exported = (files, from, format) => files.slice(from).find(([name]) => !extensions[format] || new RegExp("[.](" + extensions[format] + ")$", "i").test(name));
  H.menu = async (top, item) => {
    const parent = named("[role=menubar] button", top);
    if (!parent) return "no menu " + top;
    if (parent.getAttribute("aria-expanded") !== "true") parent.click();
    const entry = await until(() => named("[role=menu] [role^=menuitem]", item), 5000);
    if (!entry) return "no menu item " + item;
    H.lastMenuAction = { group: top, requested: item, label: entry.textContent?.trim().slice(0, 180), id: entry.id, disabled: entry.matches(':disabled,[aria-disabled="true"]') };
    entry.click();
    return "ok";
  };
  H.pattern = (w, h) => {
    const canvas = new OffscreenCanvas(w, h);
    const g = canvas.getContext("2d");
    const image = g.createImageData(w, h);
    const d = image.data;
    for (let y = 0, s = 0; y < h; y++)
      for (let x = 0; x < w; x++, s += 4) (d[s] = (x * 7 + y * 3) & 255), (d[s + 1] = (x ^ y) & 255), (d[s + 2] = ((x * y) >> 4) & 255), (d[s + 3] = 255);
    g.putImageData(image, 0, 0);
    return canvas;
  };
  H.give = async (blob, name) => {
    const input = H.picks.at(-1);
    if (!input) return "no file input";
    const transfer = new DataTransfer();
    transfer.items.add(new File([blob], name, { type: blob.type }));
    input.files = transfer.files;
    input.dispatchEvent(new Event("change", { bubbles: true }));
    return "fed " + name + " " + blob.size;
  };
  H.pick = async (item) => {
    const count = H.picks.length;
    const chosen = await H.menu("File", item);
    if (chosen !== "ok") return chosen;
    return (await until(() => H.picks.length > count, 15000)) ? "ok" : "no picker";
  };
  H.importImage = async (w, h, type = "image/png") => {
    const blob = await H.pattern(w, h).convertToBlob({ type, quality: 0.92 });
    const picked = await H.pick("Import Image");
    return picked === "ok" ? H.give(blob, "p" + w + "x" + h + "." + type.split("/")[1]) : picked;
  };
  H.button = (text) => [...document.querySelectorAll("button, [role=button]")].find((e) => e.textContent.trim() === text && e.getClientRects().length);
  H.exportButton = (format) => [...document.querySelectorAll("button, [role=button]")].find((button) => button.textContent.trim() === "Execute" && button.getClientRects().length && button.id.toLowerCase().includes(".export" + format.toLowerCase().replace(/[^a-z]/g, "") + "-"));
  H.exportAs = async (format) => {
    const count = H.out.length;
    const own = () => H.exportButton(format);
    const chosen = await H.menu("File", "Export " + format);
    if (chosen !== "ok") { H.exportFailure = chosen; return null; }
    const execute = await until(() => H.exported(H.out, count, format) || own(), 8000);
    if (execute && execute instanceof Element) {
      const ready = () => [own()].find((button) => button && button.getAttribute("aria-disabled") !== "true");
      (await until(ready, 20000))?.click();
    }
    const result = await until(() => H.exported(H.out, count, format), 90000);
    H.exportFailure = result ? undefined : JSON.stringify({ format, execute: Boolean(own()), notices: [...document.querySelectorAll("[data-notice-code]")].map((node) => [node.getAttribute("data-notice-code"), node.textContent?.slice(0, 200)]) });
    return result ?? null;
  };
  H.pixels = async (blob) => {
    const bitmap = await createImageBitmap(blob, { premultiplyAlpha: "none", colorSpaceConversion: "none" });
    const g = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d");
    g.drawImage(bitmap, 0, 0);
    return { w: bitmap.width, h: bitmap.height, d: g.getImageData(0, 0, bitmap.width, bitmap.height).data };
  };
  H.shot = async () => {
    const file = await H.exportAs("PNG");
    if (!file) return "no export";
    const image = await H.pixels(file[1]);
    let sum = 0;
    let alpha = 0;
    let hash = 0;
    for (let s = 0; s < image.d.length; s += 4) {
      sum += image.d[s] + image.d[s + 1] + image.d[s + 2];
      alpha += image.d[s + 3];
      hash = (Math.imul(hash, 31) + image.d[s] + (image.d[s + 1] << 8) + (image.d[s + 2] << 16) + (image.d[s + 3] << 24)) | 0;
    }
    const n = image.w * image.h;
    H.last = image;
    return image.w + "x" + image.h + " mean " + (sum / n / 3).toFixed(1) + " alpha " + (alpha / n).toFixed(0) + " #" + (hash >>> 0).toString(16);
  };
  H.faults = () => {
    const text = document.body.innerText;
    return {
      stopped: /This plugin stopped|Dieses Plugin/.test(text),
      busy: text.match(/(has not answered|Cancelling|Working)[^\n]*/g),
      log: H.log.splice(0).filter((l) => /refus|fault|trap|panic|stall|uncaught|unhandled/i.test(l)).map((l) => l.slice(0, 200)).slice(-4),
    };
  };
  return "harness ready";
})();
