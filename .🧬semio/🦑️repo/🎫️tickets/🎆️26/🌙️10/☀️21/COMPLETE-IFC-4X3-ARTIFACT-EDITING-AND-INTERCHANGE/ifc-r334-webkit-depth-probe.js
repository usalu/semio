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

  try {
    mark("start");
    const response = await fetch("/proof-quantity.ifc");
    if (!response.ok) throw Error("source unavailable");
    const source = await response.arrayBuffer();
    const text = new TextDecoder().decode(source);
    const mm = text.includes("#8=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);");
    const before = "#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,"+(mm?"3000.":"3.")+");";
    const after = before.replace(mm?"3000.":"3.",mm?"4000.5":"4.5");
    if (text.split(before).length !== 2) throw Error("unexpected relationship identity");
    const editedText=text.replace(before,after);
    const [original,edited]=await Promise.all([hash(source),hash(new TextEncoder().encode(editedText))]);

    mark("language");
    select(await control("language"), "de");
    mark("sample");
    const file = await wait(() => byId("file")?.matches(":enabled") && typeof byId("file").onchange === "function" && byId("file"));
    const transfer = new DataTransfer();
    transfer.items.add(new File([source], "psets.ifc", {type: "application/x-ifc"}));
    file.files = transfer.files;
    file.dispatchEvent(new Event("change", {bubbles: true}));

    mark("selection");
    select(await control("entity-search"), "512", "input");
    await wait(() => document.querySelector('#entity option[value="512"]'));
    select(await control("entity"), "512");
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
    const input=await control("ifc-column-depth");
    if(input.labels[0]?.textContent!=="Extrusionstiefe ("+(mm?"mm":"m")+")")throw Error("incorrect depth unit label");
    select(input,mm?"4000,5":"4,5","input");
    (await control("ifc-column-depth-apply")).click();
    await control("undo");
    await exact(edited);
    await control("download-preview");
    if(canvas.toDataURL()===frame)throw Error("depth did not change model raster");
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
    report({ok: true, engine: navigator.userAgent, history, rasterChanged: true, ifc: await blob.text()});
  } catch (error) {
    report({ok: false, engine: navigator.userAgent, error: phase+": "+String(error)});
  }
})();
true;
