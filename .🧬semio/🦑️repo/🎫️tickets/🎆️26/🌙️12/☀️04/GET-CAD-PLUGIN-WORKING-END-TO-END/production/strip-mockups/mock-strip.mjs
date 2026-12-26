const P = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/production";
const { session, close, sleep } = await import(P + "/checks-lib.mjs");
const [url, out, lang = "en"] = process.argv.slice(2);
const german = async s => {
  if (lang !== "de") return;
  await s.page.getByText("View", { exact: true }).first().click(); await sleep(700);
  await s.page.locator("[role^=menuitem]").filter({ hasText: "Set Locale" }).first().click(); await sleep(1500);
  await s.page.getByRole("combobox", { name: "Language" }).click(); await sleep(800);
  await s.page.getByRole("option", { name: /Deutsch|German/ }).click(); await sleep(800);
  await s.page.getByText("Execute", { exact: true }).click(); await sleep(5000);
  await s.settle(); await s.click(20, 250); await sleep(800);
};
const arrange = (page, variant) => page.evaluate(variant => {
  const strip = document.querySelector("#cad-play-shape [data-slot='window-tool-step'] > div") ?? document.querySelector("[data-slot='window-tool-step'] > div");
  if (!strip) return "no prompt";
  const body = strip.closest("[data-slot='window-body']"), host = body.firstElementChild, box = body.getBoundingClientRect();
  const line = document.createElement("div");
  line.textContent = [...strip.querySelectorAll("[data-slot='window-tool-step-text'],[data-slot='window-tool-value'],[data-slot='window-tool-step-row']")].map(e => e.textContent.trim()).join("  ·  ");
  Object.assign(line.style, { whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", fontSize: "12px", lineHeight: "20px", padding: "0 8px", color: "inherit" });
  if (variant === "band" && box.width < 512) return `no band: window ${Math.round(box.width)}px is narrower than 512px, the prompt stays on the drawing`;
  strip.parentElement.style.display = "none";
  if (variant === "band") {
    Object.assign(line.style, { flex: "0 0 auto", height: "22px", textAlign: "center", borderTop: "1px solid currentColor" });
    host.after(line);
    window.dispatchEvent(new Event("resize"));
  } else {
    const tabs = [...document.querySelectorAll("[data-slot='mode-dock-tab']")].map(e => e.getBoundingClientRect()).filter(r => r.bottom <= box.top + 4 && r.left >= box.left - 2 && r.left < box.right);
    const tab = tabs.sort((a, b) => b.bottom - a.bottom)[0];
    const left = tab ? tab.right + 70 : box.left + 140, top = tab ? tab.top + (tab.height - 20) / 2 : box.top + 2;
    Object.assign(line.style, { position: "fixed", left: left + "px", top: top + "px", width: box.right - left - 6 + "px", zIndex: 9999 });
    document.body.append(line);
  }
  const probe = line.cloneNode(); probe.textContent = strip.querySelector("[data-slot='window-tool-step-text']").textContent; Object.assign(probe.style, { position: "fixed", width: "auto", left: "0px", top: "-100px", overflow: "visible" }); document.body.append(probe); const step = probe.scrollWidth; probe.remove();
  return `step alone ${step}px; text ${line.scrollWidth}px in ${line.clientWidth}px; window ${Math.round(box.width)}x${Math.round(box.height)}`;
}, variant);
for (const variant of ["band", "head"]) for (const [size, width, height] of lang === "de" ? [["desktop", 1400, 900]] : [["desktop", 1400, 900], ["phone", 390, 780]]) {
  const s = await session(url); await s.page.setViewportSize({ width, height }); await s.open(); await german(s);
  await s.page.keyboard.press("Shift+B"); await sleep(700);
  const box = await s.page.locator(".semio-world-3d-host").first().boundingBox();
  await s.click(box.x + box.width * 0.2, box.y + box.height * 0.75); await sleep(900);
  console.log(variant, size + ":", await arrange(s.page, variant)); await sleep(1500);
  await s.page.screenshot({ path: `${out}-${variant}-${size}-${lang}.png` });
  await s.close();
}
await close();
