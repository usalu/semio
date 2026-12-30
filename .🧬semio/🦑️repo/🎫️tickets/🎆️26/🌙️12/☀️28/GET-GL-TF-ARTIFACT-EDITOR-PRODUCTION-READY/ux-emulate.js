const emulate = () => page.evaluate(() => {
  const stack = document.querySelector('[data-slot="surface-control-stack"]');
  const bar = document.querySelector('[data-slot="rig-transport"]').parentElement;
  bar.style.maxHeight = "none";
  const body = stack.closest('[data-slot="window-body"]');
  const box = stack.getBoundingClientRect(); let bottom = box.bottom; const used = [];
  for (const chrome of body.querySelectorAll('[data-slot="utility-bar-overlay"], [data-window-frame-chip][data-dock="bottom"]')) {
    const rect = chrome.getBoundingClientRect(); used.push([chrome.getAttribute("data-slot"), Math.round(rect.top), Math.round(rect.height), chrome.closest('[data-slot="window-body"]') === body]);
    if (rect.height > 0 && rect.left < box.right && rect.right > box.left && rect.top > box.top + box.height / 2) bottom = Math.min(bottom, rect.top);
  }
  stack.style.paddingBottom = `${Math.ceil(box.bottom - bottom)}px`;
  const r = bar.getBoundingClientRect();
  return { pad: stack.style.paddingBottom, bar: [r.left, r.top, r.width, r.height].map(Math.round), used, covered: [...document.querySelectorAll('[data-slot="rig-transport"] button')].filter((b) => { const q = b.getBoundingClientRect(); return !b.contains(document.elementFromPoint(q.x + q.width / 2, q.y + q.height / 2)); }).map((b) => b.id) };
});
const wide = await emulate(); await h.shot("figure-fixed");
await page.setViewportSize({ width: 375, height: 740 }); await h.sleep(3000);
const narrow = await emulate(); await h.shot("figure-fixed-phone");
return { wide, narrow };
