/** 🔬️ Selecting with a frame: from the left, from the right, from empty paper, from off the paper, across one edge only, and with Shift. Judged by the status line and by what Delete then removes. */
export default async (s, { a, b, mod }) => {
  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
  await s.shape(a); await s.shape(b);
  const selected = () => s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]').textContent({ timeout: 2000 }).then(text => text.match(/(\d+) (?:selected|ausgewählt)/)?.[1] ?? "?", () => "no status");
  await s.counts(2, null);
  const cases = [
    ["from off the paper, left to right", [0.2, 0.29], [0.8, 0.62], 2],
    ["from off the paper, right to left", [0.8, 0.29], [0.2, 0.62], 2],
    ["from off the paper, bottom to top", [0.8, 0.62], [0.2, 0.29], 2],
    ["from empty paper, left to right", [0.28, 0.29], [0.72, 0.6], 2],
    ["from empty paper, right to left", [0.72, 0.29], [0.28, 0.6], 2],
    ["from empty paper between the shapes to the right, around one", [0.5, 0.29], [0.72, 0.6], 1],
    ["right to left, only crossing one shape", [0.72, 0.4], [0.66, 0.6], null],
    ["left to right, only crossing one shape", [0.5, 0.4], [0.58, 0.6], null],
    ["with Shift, adding the second to a clicked first", [0.5, 0.29], [0.72, 0.6], 2, { modifiers: ["Shift"] }, [0.375, 0.4]],
  ];
  for (const [name, from, to, want, options, first] of cases) {
    await s.key(`${mod}+Shift+a`); await sleep(1500);
    await s.tool("selectDirect", "v"); await sleep(1500);
    if (first) { await s.click(first); await sleep(2500); }
    await s.drag(from, to, options ?? {}); await sleep(3000);
    const counted = await selected();
    await s.page.screenshot({ path: `${s.folder}/${name.replace(/\W+/g, "-")}.png` });
    await s.key("Delete"); await sleep(3000);
    const left = (await s.doc()).layers.length;
    console.log(`[marquee] ${name}: status says ${counted} selected, Delete removed ${2 - left}${want === null ? "" : ` (wanted ${want})`}`);
    if (left < 2) { await s.key(`${mod}+z`); await s.expect("both shapes again", d => d.layers.length === 2); }
  }
  for (const [name, modifiers] of [["Escape during the frame", []], ["with Ctrl", ["Control"]]]) {
    await s.key(`${mod}+Shift+a`); await sleep(1500);
    await s.tool("selectDirect", "v"); await sleep(1500);
    const from = await s.at([0.2, 0.29]), to = await s.at([0.8, 0.62]), was = JSON.stringify((await s.doc()).layers);
    for (const key of modifiers) await s.page.keyboard.down(key);
    await s.page.mouse.move(...from); await s.page.mouse.down(); await s.page.mouse.move(...to, { steps: 12 });
    if (!modifiers.length) await s.page.keyboard.press("Escape");
    await s.page.mouse.up();
    for (const key of modifiers) await s.page.keyboard.up(key);
    await sleep(3000);
    console.log(`[marquee] ${name}: status says ${await selected()} selected, document ${JSON.stringify((await s.doc()).layers) === was ? "unchanged" : "CHANGED"}`);
  }
};
