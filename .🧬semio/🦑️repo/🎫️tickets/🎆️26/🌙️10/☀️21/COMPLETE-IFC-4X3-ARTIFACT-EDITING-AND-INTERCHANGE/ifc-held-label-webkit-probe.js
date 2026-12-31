(async () => {
  const report = value => window.webkit.messageHandlers.proof.postMessage(value);
  let phase = "start";
  const mark = value => { phase = value; report({ phase }); };
  const get = id => document.getElementById(id);
  const wait = async (predicate, label) => {
    const end = performance.now() + 10000;
    while (performance.now() < end) {
      const result = predicate();
      if (result) return result;
      await new Promise(resolve => setTimeout(resolve, 25));
    }
    throw Error(label + " · " + get("status")?.textContent + " · " + get("property-status")?.textContent);
  };
  const enabled = id => wait(() => get(id) && !get(id).matches(":disabled") && !get(id).hidden && get(id).getClientRects().length && get(id), id);
  const click = async id => (await enabled(id)).click();
  const set = (id, value, event = "change") => {
    const field = get(id);
    field.value = value;
    field.dispatchEvent(new Event(event, { bubbles: true }));
  };
  try {
    mark("start");
    const response = await fetch("/proof-quantity.ifc");
    if (!response.ok) throw Error("missing IFC fixture");
    const bytes = await response.arrayBuffer();
    mark("language");
    await enabled("language");
    set("language", "en");
    mark("sample");
    const input = await wait(() => get("file")?.onchange && get("file"), "active file control");
    const transfer = new DataTransfer();
    transfer.items.add(new File([bytes], "architecture.ifc", { type: "application/x-ifc" }));
    input.files = transfer.files;
    input.dispatchEvent(new Event("change", { bubbles: true }));
    await enabled("entity-search");
    mark("selection");
    set("entity-search", "#44", "input");
    await wait(() => get("entity")?.querySelector('option[value="44"]'), "entity 44");
    set("entity", "44");
    await click("inspect-properties");
    await wait(() => get("property-selector")?.querySelector('option[value="o:50:49:47"]'), "private label");
    set("property-selector", "o:50:49:47");
    await click("earlier-property-check");
    await enabled("property-apply");
    set("property-value", "Pending fire rating", "input");
    await click("inspect-materials");
    const material = await wait(() => get("material-rows")?.querySelector('button[data-material-id="52"]'), "concrete");
    if (!material.isConnected) throw Error("material row disappeared");
    await click("material-create-title");
    await enabled("material-create-name");
    set("material-create-name", "Changed concrete", "input");
    await click("material-create-apply");
    mark("edit");
    const retry = await enabled("earlier-property-revalidate");
    if (get("property-value").value !== "Pending fire rating" || !get("property-value").readOnly || !get("property-apply").disabled) throw Error("stale draft became writable");
    retry.focus();
    retry.click();
    await enabled("property-apply");
    if (get("property-value").value !== "Pending fire rating" || get("property-value").readOnly || document.activeElement !== get("property-value")) throw Error("recheck lost the draft or focus");
    await click("property-apply");
    await wait(() => get("property-status").textContent.includes("Property updated"), "property update");
    mark("export");
    const create = URL.createObjectURL.bind(URL);
    let native;
    URL.createObjectURL = blob => { native = blob; return create(blob); };
    await click("export");
    const blob = await wait(() => native instanceof Blob && native, "export blob");
    URL.createObjectURL = create;
    report({ ok: true, engine: navigator.userAgent, property: 47, material: 52, ifc: await blob.text() });
  } catch (error) {
    report({ ok: false, engine: navigator.userAgent, error: phase + ": " + String(error) });
  }
})();
true;
