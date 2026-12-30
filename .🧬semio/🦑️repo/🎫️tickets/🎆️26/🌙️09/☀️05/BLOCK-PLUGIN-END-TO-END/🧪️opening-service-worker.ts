import { chromium } from "playwright";
for (const channel of ["chrome"]) {
  const b = await chromium.launch({ channel });
  const p = await b.newPage();
  const errors: string[] = [];
  p.on("console", m => m.type() === "error" && errors.push(m.text() + " @ " + m.location().url));
  await p.goto("http://localhost:6310/block3d/");
  await p.waitForSelector("[data-semio-os-ready]", { state: "attached" });
  console.log(await p.evaluate(async () => { const r = await navigator.serviceWorker.getRegistration("/"); return { state: r?.active?.state ?? r?.installing?.state ?? null, controller: !!navigator.serviceWorker.controller }; }), errors);
  await b.close();
}
