// 📐️ A step for session.ts: the open editor at desktop, tablet and phone sizes; names the controls that leave the screen. Set `globalThis.theme` to label the pictures.
for (const [width, height, name] of [[1280, 800, "1280"], [2560, 1440, "2560"], [820, 1180, "tablet"], [390, 844, "phone"]]) {
  await page.setViewportSize({ width, height }); await page.waitForTimeout(2500); await shot(`house-${globalThis.theme ?? "light"}-${name}`);
  log(name, "off screen", await page.evaluate(() => [...document.querySelectorAll("button,[role=tab],[role=menuitem]")].filter((element) => { const box = element.getBoundingClientRect(); return box.width > 0 && (box.right > innerWidth + 1 || box.left < -1); }).map((element) => element.id || element.innerText.slice(0, 20)).slice(0, 8)));
}
await page.setViewportSize({ width: 1600, height: 1000 });
