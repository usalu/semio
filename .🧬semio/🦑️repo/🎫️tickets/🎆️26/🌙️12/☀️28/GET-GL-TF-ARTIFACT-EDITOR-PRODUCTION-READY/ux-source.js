await page.setViewportSize({ width: 1440, height: 900 }); await h.start(); await h.sleep(33000);
await page.getByRole("button", { name: /Add box/i }).first().click().catch(async () => { await page.getByText("Add box", { exact: true }).first().click(); });
await h.sleep(1500);
await page.getByRole("tab", { name: "Source" }).first().click().catch(async () => { await page.getByText("Source", { exact: true }).first().click(); });
await h.sleep(3000); await h.shot("source");
return await page.evaluate(() => {
  const host = document.querySelector(".semio-text-editor-host");
  if (!host) return "no host " + document.body.innerText.slice(0, 500);
  const spans = [...host.querySelectorAll("*")].filter((e) => e.childElementCount === 0 && /schema|document/.test(e.textContent)).slice(0, 3);
  return { html: host.innerHTML.slice(0, 2500), spans: spans.map((e) => [e.tagName, e.className, JSON.stringify(e.textContent.slice(0, 80)), getComputedStyle(e).whiteSpace]), canvases: host.querySelectorAll("canvas").length };
});
