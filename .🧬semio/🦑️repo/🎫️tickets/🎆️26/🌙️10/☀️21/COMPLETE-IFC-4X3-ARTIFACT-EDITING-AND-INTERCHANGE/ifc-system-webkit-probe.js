(async () => {
  const report = value => window.webkit.messageHandlers.proof.postMessage(value);
  let phase = "start";
  const mark = value => { phase = value; report({ phase }); };
  const wait = async predicate => {
    for (let i = 0; i < 400; i++) {
      const value = await predicate();
      if (value) return value;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    throw Error(`timeout at ${phase}`);
  };
  try {
    mark("start");
    const vector = await (await fetch("/proof-case.json")).json();
    mark("vector");
    const created = [];
    const create = URL.createObjectURL.bind(URL);
    URL.createObjectURL = blob => { created.push(blob); return create(blob); };
    const change = (node, value) => {
      node.value = value;
      node.dispatchEvent(new Event("change", { bubbles: true }));
    };
    mark("language");
    const language = await wait(() => {
      const selector = document.querySelector("#language");
      return selector && !selector.disabled && document.readyState === "complete" && selector;
    });
    change(language, "en");
    mark("sample");
    const sample = await wait(() => {
      const button = document.querySelector("#sample");
      const status = document.querySelector("#loader-status")?.textContent;
      if (status === "The IFC editor could not load") throw Error(status);
      return button && !button.disabled && !status && typeof button.onclick === "function" && button;
    });
    sample.click();
    mark("selection");
    const entity = await wait(() => {
      const element = document.querySelector("#entity");
      return element && Array.from(element.options).some(option => option.value === "16") && element;
    });
    change(entity, "16");
    const frame = () => {
      const canvas = document.querySelector("#view");
      if (!canvas || !canvas.width || !canvas.height || !canvas.getBoundingClientRect().width ||
          getComputedStyle(canvas).visibility !== "visible" || getComputedStyle(canvas).display === "none") return;
      const pixels = canvas.getContext("2d").getImageData(0, 0, canvas.width, canvas.height).data;
      let count = 0;
      for (let i = 3; i < pixels.length; i += 4) if (pixels[i] > 0) count++;
      return count > 100 ? { count, image: canvas.toDataURL() } : undefined;
    };
    mark("raster");
    const painted = await wait(async () => {
      const before = frame();
      if (!before) return;
      await new Promise((resolve, reject) => {
        let pending = 0;
        const timeout = setTimeout(() => { cancelAnimationFrame(pending); reject(Error("animation frame timeout at raster")); }, 2000);
        pending = requestAnimationFrame(() => { pending = requestAnimationFrame(() => { clearTimeout(timeout); resolve(); }); });
      });
      const after = frame();
      return after && after.image === before.image ? after : undefined;
    });
    mark("edit");
    const field = await wait(() => {
      const input = document.querySelector("#name");
      return input && input.value === vector.geometryName && input;
    });
    field.value = vector.geometryEdit;
    field.dispatchEvent(new Event("input", { bubbles: true }));
    const apply = document.querySelector("#apply");
    if (!apply || apply.disabled) throw Error("apply unavailable");
    apply.click();
    await wait(() => { const undo = document.querySelector("#undo"); return undo && !undo.disabled; });
    mark("export");
    const count = created.length;
    const button = document.querySelector("#export");
    if (!button || button.disabled) throw Error("export unavailable");
    button.click();
    const blob = await wait(() => created.length > count && created.at(-1));
    const text = await blob.text();
    if (!text.includes(vector.geometryEdit)) throw Error("export missing edit");
    report({ ok: true, engine: navigator.userAgent, entity: entity.value, pixels: painted.count, ifc: text });
  } catch (error) {
    report({ ok: false, error: `${phase}: ${String(error)}`, engine: navigator.userAgent });
  }
})();
true;
