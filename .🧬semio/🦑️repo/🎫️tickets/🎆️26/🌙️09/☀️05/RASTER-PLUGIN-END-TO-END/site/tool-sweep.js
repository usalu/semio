/** 🧰️ Every tool once by its key, with a gesture on the canvas; needs the Artifact and History panels open and a layer selected. Results in `window.__sweep`. */
(() => {
  const sleep = (ms) => new Promise((done) => { const worker = new Worker(URL.createObjectURL(new Blob([`setTimeout(()=>postMessage(0),${ms})`]))); worker.onmessage = () => { worker.terminate(); done(); }; });
  const state = (window.__sweep = { results: [], errors: [], done: false, stopped: false });
  const report = console.error.bind(console);
  console.error = (...parts) => { state.errors.push(parts.map(String).join(" ").slice(0, 220)); report(...parts); };
  const warned = console.warn.bind(console);
  console.warn = (...parts) => { state.errors.push("warn " + parts.map(String).join(" ").slice(0, 220)); warned(...parts); };
  const press = (letter, shift) => (document.activeElement && document.activeElement !== document.body ? document.activeElement : window).dispatchEvent(new KeyboardEvent("keydown", { key: shift ? letter.toUpperCase() : letter, code: "Key" + letter.toUpperCase(), shiftKey: shift, bubbles: true, cancelable: true }));
  const pointer = (target, type, x, y, buttons, extra) => target.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 1, pointerType: "mouse", isPrimary: true, button: type === "pointermove" ? -1 : 0, buttons, clientX: x, clientY: y, pressure: buttons ? 0.5 : 0, ...extra }));
  const gesture = (x0, y0, x1, y1, extra = {}) => {
    const target = document.elementFromPoint(x0, y0);
    pointer(target, "pointerdown", x0, y0, 1, extra);
    for (let step = 1; step <= 10 && (x0 !== x1 || y0 !== y1); step++) pointer(target, "pointermove", x0 + ((x1 - x0) * step) / 10, y0 + ((y1 - y0) * step) / 10, 1, extra);
    pointer(target, "pointerup", x1, y1, 0, extra);
  };
  const history = () => { const text = document.body.innerText; const at = text.indexOf("COMMANDS"); return at < 0 ? [] : text.slice(at + 8).split("\n").map((line) => line.trim()).filter(Boolean).filter((line) => !/^(Toggle Panel|Switch Panel Tab)$/.test(line)); };
  const tools = [
    ["selectLayers v", "v", false, "click"], ["transformMove q", "q", false, "drag"], ["transformFree shift+t", "t", true, "drag"], ["transformCrop c", "c", false, "drag"],
    ["selectMarquee m", "m", false, "drag"], ["selectEllipse o", "o", false, "drag"], ["selectLasso l", "l", false, "loop"], ["selectWand w", "w", false, "click"],
    ["paintBrush b", "b", false, "drag"], ["paintPencil p", "p", false, "drag"], ["paintEraser e", "e", false, "drag"], ["paintMagicEraser shift+e", "e", true, "click"],
    ["paintBucket g", "g", false, "click"], ["paintGradient shift+g", "g", true, "drag"], ["retouchClone s", "s", false, "clone"], ["retouchHeal j", "j", false, "clone"],
    ["retouchSmudge r", "r", false, "drag"], ["retouchDodge k", "k", false, "drag"], ["retouchBurn shift+k", "k", true, "drag"], ["sampleColor i", "i", false, "click"],
    ["addText t", "t", false, "click"], ["addShape u", "u", false, "drag"], ["zoomCanvas z", "z", false, "click"],
  ];
  (async () => {
    let row = 0;
    for (const [name, letter, shift, kind] of tools) {
      if (/This plugin stopped/.test(document.body.innerText)) { state.stopped = true; break; }
      let reselected = false;
      if (document.body.innerText.includes("Select a pixel layer to edit")) {
        document.querySelector("[role=treeitem] button")?.click();
        reselected = true;
        await sleep(7000);
      }
      const errorsBefore = state.errors.length;
      const before = history();
      press(letter, shift);
      await sleep(6000);
      const y = 190 + (row++ % 8) * 48;
      if (kind === "click") gesture(300, y, 300, y);
      else if (kind === "loop") { const target = document.elementFromPoint(200, y); pointer(target, "pointerdown", 200, y, 1); for (const [dx, dy] of [[60, -20], [120, 10], [90, 70], [20, 60], [0, 0]]) pointer(target, "pointermove", 200 + dx, y + dy, 1); pointer(target, "pointerup", 200, y, 0); }
      else if (kind === "clone") { gesture(200, 250, 200, 250, { altKey: true }); await sleep(3000); gesture(360, y, 440, y + 20); }
      else gesture(220, y, 420, y + 60);
      await sleep(9000);
      const after = history();
      const fresh = after.length && (after[0] !== before[0] || after.length > before.length) ? after[0] : null;
      const hint = document.body.innerText.match(/(changed while[^\n]*|Set a source point[^\n]*|This layer[^\n]*|Select a pixel layer[^\n]*|Painting changes pixels[^\n]*)/)?.[0] ?? null;
      state.results.push({ name, recorded: fresh, hint, reselected, stopped: /This plugin stopped/.test(document.body.innerText), errors: state.errors.slice(errorsBefore, errorsBefore + 2) });
    }
    state.done = true;
  })();
  return "started";
})();
