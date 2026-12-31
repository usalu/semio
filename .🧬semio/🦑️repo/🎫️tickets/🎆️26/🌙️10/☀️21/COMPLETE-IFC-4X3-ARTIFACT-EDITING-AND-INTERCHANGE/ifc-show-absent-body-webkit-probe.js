(async () => {
  const row = globalThis.ifcShowSelectedCase;
  const report = value => window.webkit.messageHandlers.proof.postMessage(value);
  let phase = "start";
  const mark = value => { phase = value; report({ phase }); };
  const get = id => document.getElementById(id);
  const wait = async (predicate, label, timeout = 10000) => {
    const deadline = performance.now() + timeout;
    while (performance.now() < deadline) {
      const value = predicate();
      if (value) return value;
      await new Promise(resolve => setTimeout(resolve, 25));
    }
    throw Error(label + " · " + get("status")?.textContent + " · " + get("selected-preview")?.nextElementSibling?.textContent);
  };
  const enabled = id => wait(() => get(id)?.matches(":enabled") && !get(id).hidden && get(id), id);
  const click = async id => (await enabled(id)).click();
  const set = (id, value, type = "change") => {
    const control = get(id);
    control.value = String(value);
    control.dispatchEvent(new Event(type, { bubbles: true }));
  };
  const select = async id => {
    set("entity-search", "#" + id, "input");
    await wait(() => get("entity")?.querySelector('option[value="' + id + '"]'), "entity " + id);
    set("entity", id);
    await wait(() => get("entity").value === String(id), "selection " + id);
  };
  const loaded = row.language === "en" ? "Body loaded." : "Körper geladen.";
  const load = async () => {
    await click("selected-preview");
    await wait(() => get("selected-preview").nextElementSibling.textContent === loaded && get("focus-selection").matches(":enabled"), "selected body");
  };
  const hide = async () => {
    await click("hide-selection");
    await wait(() => get("hide-selection").getAttribute("aria-pressed") === "true", "hidden occurrence");
  };
  try {
    mark("start");
    const response = await fetch("/proof-quantity.ifc");
    if (!response.ok) throw Error("missing IFC fixture");
    const original = await response.arrayBuffer();
    mark("language");
    await enabled("language");
    set("language", row.language);
    mark("sample");
    const input = await wait(() => get("file")?.onchange && get("file"), "active file control");
    const transfer = new DataTransfer();
    transfer.items.add(new File([original], row.fixture, { type: "application/x-ifc" }));
    input.files = transfer.files;
    input.dispatchEvent(new Event("change", { bubbles: true }));
    await wait(() => get("entity-search")?.matches(":enabled"), "document", 25000);
    mark("selection");
    await select(row.sibling);
    await hide();
    await select(row.product);
    await load();
    await hide();
    await select(row.next);
    await load();
    await select(row.product);
    if (!get("focus-selection").disabled || !get("selected-preview").disabled) throw Error("temporarily absent body became selectable");
    const expected = row.language === "en" ? "Show selection" : "Auswahl einblenden";
    if (get("hide-selection").textContent !== expected) throw Error("wrong reveal label");
    await click("hide-selection");
    await enabled("selected-preview");
    if (!get("focus-selection").disabled) throw Error("reveal loaded geometry implicitly");
    mark("edit");
    await load();
    await select(row.sibling);
    if (get("hide-selection").getAttribute("aria-pressed") !== "true" || !get("focus-selection").disabled) throw Error("hidden sibling was changed");
    mark("export");
    const create = URL.createObjectURL.bind(URL);
    let native;
    URL.createObjectURL = blob => { native = blob; return create(blob); };
    await click("export");
    const blob = await wait(() => native instanceof Blob && native, "export blob");
    URL.createObjectURL = create;
    report({ ok: true, engine: navigator.userAgent, displayed: row.product, hidden: row.sibling, ifc: await blob.text() });
  } catch (error) {
    report({ ok: false, engine: navigator.userAgent, error: phase + ": " + String(error) });
  }
})();
true;
