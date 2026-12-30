(async () => {
  const report = value => window.webkit.messageHandlers.proof.postMessage(value);
  let phase = "start";
  const mark = value => { phase = value; report({phase}); };
  const wait = async predicate => {
    const until = performance.now() + 7000;
    while (performance.now() < until) {
      const result = await predicate();
      if (result) return result;
      await new Promise(resolve => setTimeout(resolve, 25));
    }
    throw Error("timed out");
  };
  const byId = id => document.getElementById(id);
  const control = id => wait(() => byId(id)?.matches(":enabled") && !byId(id).hidden && byId(id));
  const select = (el, value, event = "change") => {
    el.value = value;
    el.dispatchEvent(new Event(event, {bubbles: true}));
  };
  const hash = async bytes => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)), b => b.toString(16).padStart(2, "0")).join("");
  const first = "#55=IFCQUANTITYAREA('NetArea',$,$,25.749999999991743);";
  const last = "#53=IFCQUANTITYVOLUME('NetVolume',$,$,6.437500000000378);";
  try {
    mark("start");
    const response = await fetch("/proof-quantity.ifc");
    if (!response.ok) throw Error("source unavailable");
    const source = await response.arrayBuffer();
    const text = new TextDecoder().decode(source);
    if (text.split(first).length !== 2 || text.split(last).length !== 2) throw Error("unexpected quantity identities");
    const area = text.replace(first, first.replace("25.749999999991743", "3.E1"));
    const both = area.replace(last, last.replace("6.437500000000378", "75.E-1"));
    const encoder = new TextEncoder();
    const [original, areaOnly, edited] = await Promise.all([hash(source), hash(encoder.encode(area)), hash(encoder.encode(both))]);

    mark("language");
    select(await control("language"), "en");
    mark("sample");
    const file = await wait(() => byId("file")?.matches(":enabled") && typeof byId("file").onchange === "function" && byId("file"));
    const transfer = new DataTransfer();
    transfer.items.add(new File([source], "official-architecture.ifc", {type: "application/x-ifc"}));
    file.files = transfer.files;
    file.dispatchEvent(new Event("change", {bubbles: true}));

    mark("selection");
    select(await control("entity-search"), "44", "input");
    await wait(() => document.querySelector('#entity option[value="44"]'));
    select(await control("entity"), "44");
    mark("raster");
    await control("download-preview");
    const canvas = byId("view");
    const frame = canvas.toDataURL();
    const pixels = canvas.getContext("2d").getImageData(0, 0, canvas.width, canvas.height).data;
    if (!pixels.some((channel, index) => index % 4 === 3 && channel !== 0)) throw Error("empty raster");

    let captured;
    const create = URL.createObjectURL.bind(URL);
    const anchorClick = HTMLAnchorElement.prototype.click;
    let suppress = false;
    URL.createObjectURL = blob => { captured = blob; return create(blob); };
    HTMLAnchorElement.prototype.click = function () {
      if (!suppress || !this.download || !this.href.startsWith("blob:")) anchorClick.call(this);
    };
    const exportHash = async native => {
      captured = undefined;
      suppress = !native;
      (await control("export")).click();
      const blob = await wait(() => captured instanceof Blob && captured);
      return { blob, sha256: await hash(await blob.arrayBuffer()) };
    };
    const history = [];
    const exact = async (target, native = false) => {
      const actual = await exportHash(native);
      history.push(actual.sha256);
      if (actual.sha256 !== target) throw Error("native IFC payload mismatch at history step "+history.length);
      return actual.blob;
    };
    const edit = async (id, unit, value) => {
      (await control("inspect-properties")).click();
      const option = "o:57:56:"+id;
      await wait(() => document.querySelector('#property-selector option[value="'+option+'"]'));
      select(await control("property-selector"), option);
      if (!byId("property-type").textContent.includes("Project unit: "+unit)) throw Error("wrong quantity unit");
      (await control("earlier-property-check")).click();
      await control("property-apply");
      const input = await control("property-number");
      const note = byId("earlier-quantity-note");
      if (input.readOnly || input.getAttribute("aria-describedby") !== "property-type earlier-quantity-note" ||
          !input.labels?.length || [...input.labels].some(label => label.contains(note))) throw Error("quantity field lost its accessible description");
      select(input, value, "input");
      (await control("property-apply")).click();
    };
    mark("edit");
    await edit(55, "m²", "30");
    await exact(areaOnly);
    await edit(53, "m³", "7.5");
    await exact(edited);
    await control("download-preview");
    if (canvas.toDataURL() !== frame) throw Error("reported quantity changed the model raster");
    for (const hash of [areaOnly, original]) {
      (await control("undo")).click();
      await exact(hash);
    }
    for (const hash of [areaOnly, edited]) {
      (await control("redo")).click();
      await exact(hash);
    }
    mark("export");
    const blob = await exact(edited, true);
    URL.createObjectURL = create;
    HTMLAnchorElement.prototype.click = anchorClick;
    report({ok: true, engine: navigator.userAgent, history, rasterUnchanged: true, ifc: await blob.text()});
  } catch (error) {
    report({ok: false, engine: navigator.userAgent, error: phase+": "+String(error)});
  }
})();
true;
