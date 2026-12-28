(async () => {
  const kind = location.pathname.includes("map") ? "map" : "terrain", again = sessionStorage.getItem("self-test") === kind, begun = performance.now();
  const say = (text) => fetch("/self-test", { method: "POST", body: `${kind} ${text}` });
  const pause = (ms) => new Promise((done) => setTimeout(done, ms));
  const errors = [];
  addEventListener("error", (event) => { if (!/ResizeObserver/.test(event.message)) errors.push(event.message); });
  addEventListener("unhandledrejection", (event) => errors.push(String(event.reason)));
  const status = () => [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean).join(" | ");
  const until = async (test, limit = 20000) => { for (const end = performance.now() + limit; performance.now() < end; await pause(100)) if (test()) return true; return false; };
  const canvas = () => [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0];
  const key = (name, extra = {}) => (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent("keydown", { key: name, code: name.length === 1 ? `Key${name.toUpperCase()}` : name, bubbles: true, cancelable: true, composed: true, ...extra }));
  const check = (name, passed) => say(`${passed ? "ok  " : "FAIL"} ${name}${passed ? "" : ` (${status().slice(0, 300)})`}`);
  if (!again) await say(`browser ${navigator.userAgent}`);
  const open = await until(() => canvas() && !document.querySelector("[data-editor-cover]"), 60000);
  await check(`${again ? "reopens" : "opens"} after ${((performance.now() - begun) / 1000).toFixed(1)} s, visible: ${document.visibilityState}`, open);
  await pause(3000);
  if (again) {
    const pressing = setInterval(() => key("a", { metaKey: true }), 2000);
    await check("the reload kept the document", kind === "map" ? await until(() => /\b2 features selected/.test(status())) : await until(() => /33 × 33|20 × 20/.test(document.body.innerText)));
    clearInterval(pressing);
    await check(`no page errors ${errors.slice(0, 3).join(" ; ")}`, errors.length === 0);
    sessionStorage.removeItem("self-test");
    return say("done");
  }
  key("a", { metaKey: true });
  await check("select all", await until(() => /\d+ features selected/.test(status())));
  await pause(6500);
  await check("the selection stays", /\d+ features selected/.test(status()));
  const points = [[8.5, 47.3], [8.6, 47.4]].map((coordinates, index) => ({ type: "Feature", properties: { name: `S${index}` }, geometry: { type: "Point", coordinates } }));
  const grid = `ncols 20\nnrows 20\nxllcorner 8\nyllcorner 47\ncellsize 0.001\n${Array.from({ length: 20 }, (_, row) => Array.from({ length: 20 }, (_, column) => 400 + row * column).join(" ")).join("\n")}\n`;
  const data = new DataTransfer();
  data.items.add(kind === "map" ? new File([JSON.stringify({ type: "FeatureCollection", features: points })], "two.geojson") : new File([grid], "grid.asc"));
  if (kind === "map") { key("Backspace"); await pause(2000); }
  for (const type of ["dragenter", "dragover", "drop"]) canvas().dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, dataTransfer: data, clientX: innerWidth / 2, clientY: innerHeight / 2 }));
  await check("a dropped file is saved", await until(() => /Saved in this browser/.test(document.body.innerText), 30000));
  await check(`no page errors ${errors.slice(0, 3).join(" ; ")}`, errors.length === 0);
  await pause(2000);
  sessionStorage.setItem("self-test", kind);
  location.reload();
})();
