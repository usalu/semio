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
  const before = "(#44),#52);",after = "(#44),#217);";
  try {
    mark("start");
    const response = await fetch("/proof-quantity.ifc");
    if (!response.ok) throw Error("source unavailable");
    const source = await response.arrayBuffer();
    const text = new TextDecoder().decode(source);
    if (text.split(before).length !== 2) throw Error("unexpected relationship identity");
    const editedText=text.replace(before,after);
    const [original,edited]=await Promise.all([hash(source),hash(new TextEncoder().encode(editedText))]);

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
    mark("edit");
    (await control("inspect-materials")).click();
    await wait(()=>document.querySelector('#material-rows button[data-material-id="52"]'));
    phase="material details";
    (await wait(()=>byId("material-create-title")?.getClientRects().length&&byId("material-create-title"))).click();
    phase="material mode";
    (await control("material-edit-mode")).click();
    phase="material option";
    await wait(()=>byId("material-create-existing")?.querySelector('option[value="217"]'));
    select(await control("material-create-existing"),"217");
    phase="material apply";
    (await control("material-create-apply")).click();
    await control("undo");
    await exact(edited);
    await control("download-preview");
    if(canvas.toDataURL()!==frame)throw Error("material changed the model raster");
    phase="undo";
    (await control("undo")).click();
    await control("redo");
    await exact(original);
    phase="redo";
    (await control("redo")).click();
    await control("undo");
    await exact(edited);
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
