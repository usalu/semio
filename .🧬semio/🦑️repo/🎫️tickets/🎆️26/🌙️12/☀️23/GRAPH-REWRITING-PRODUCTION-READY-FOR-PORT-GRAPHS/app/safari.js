/** 🧭️ Walks through the published site inside Safari's engine: start, graphs, apply, undo, a setting, an expression. Run by the GIS ticket's `site/webkit.swift`. */
(async () => {
  const lines = [], started = performance.now();
  const wait = (ms) => new Promise((wake) => setTimeout(wake, ms));
  const panel = (name) => [...document.querySelectorAll("[role=tabpanel]")].find((one) => (one.getAttribute("aria-label") ?? document.getElementById(one.getAttribute("aria-labelledby"))?.textContent ?? "").trim().startsWith(name));
  const words = (name) => [...(panel(name)?.querySelectorAll("p") ?? [])].map((one) => one.textContent).join(" | ");
  const counts = (name) => /(\d+) Nodes, (\d+) Connections/.exec([...(panel(name)?.querySelectorAll("[role=application]") ?? [])].map((one) => one.getAttribute("aria-label")).join())?.slice(1).join("/") ?? "?";
  const until = async (label, test, ms = 40000) => {
    const from = performance.now();
    while (performance.now() - from < ms) { if (test()) { lines.push(`ok   ${label} (${Math.round(performance.now() - from)} ms)`); return true; } await wait(50); }
    lines.push(`FAIL ${label}: Before ${counts("Before")}, After ${counts("After")}, ${words("After")}`);
    return false;
  };
  const press = (name, text) => { const button = [...(panel(name)?.querySelectorAll("button") ?? [])].find((one) => (one.getAttribute("aria-label") ?? one.textContent).trim() === text); button?.click(); return button !== undefined; };
  await until("the example is calculated", () => /Finished after 2 steps/.test(words("After")), 90000);
  lines.push(`     ${Math.round(performance.now())} ms after the page began; WebGPU ${"gpu" in navigator}`);
  await wait(1500);
  const drawn = [...document.querySelectorAll("canvas")].filter((canvas) => canvas.width > 100).map((canvas) => {
    const copy = document.createElement("canvas"); [copy.width, copy.height] = [canvas.width, canvas.height];
    const context = copy.getContext("2d"); context.drawImage(canvas, 0, 0);
    const pixels = context.getImageData(0, 0, copy.width, copy.height).data, seen = new Set();
    for (let at = 0; at < pixels.length; at += 4) if (pixels[at + 3] > 200) seen.add((pixels[at] << 16) | (pixels[at + 1] << 8) | pixels[at + 2]);
    return seen.size;
  });
  lines.push(`     colours per canvas: ${drawn.join(" ")}`);
  if (!press("After", "Apply to graph")) lines.push("FAIL no button Apply to graph");
  await until("applying changes the graph to 6/3", () => counts("Before") === "6/3");
  window.dispatchEvent(new KeyboardEvent("keydown", { key: "z", code: "KeyZ", metaKey: true, bubbles: true }));
  document.activeElement?.dispatchEvent(new KeyboardEvent("keydown", { key: "z", code: "KeyZ", metaKey: true, bubbles: true }));
  await until("undo brings back 4/1", () => counts("Before") === "4/1");
  press("Parameters", "Apply once");
  await until("one step only", () => /Finished after 1 step\b/.test(words("After")));
  await wait(3000);
  lines.push(`     saved: ${/Saved in this browser/.test(document.body.innerText)}; ${[...document.querySelectorAll("[role=alert]")].map((one) => one.textContent).join(" | ") || "no alert"}`);
  return lines.join("\n");
})()
