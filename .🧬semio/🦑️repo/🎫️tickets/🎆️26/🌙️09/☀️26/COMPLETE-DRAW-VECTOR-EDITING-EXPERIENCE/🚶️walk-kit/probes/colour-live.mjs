/** 🔬️ Does the canvas follow the fill colour while the picker is still open (input events), and is the value written on change? */
export default async (s, { a }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const id = await s.shape(a); await s.panel("artifact"); await s.pick(id); await s.inspects(id);
  await (await s.inspector("fillColor.input")).click(); await sleep(1000);
  const picker = s.page.locator('input[type="color"]').first(), before = await s.settled(), was = JSON.stringify((await s.doc()).layers[0].attributes.fill);
  const set = (value, type) => picker.evaluate((input, [value, type]) => { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(input, value); input.dispatchEvent(new Event(type, { bubbles: true })); }, [value, type]);
  await set("#1060e0", "input"); await sleep(2500);
  console.log(`[colour] while picking: canvas ${(await s.settled()).equals(before) ? "UNCHANGED" : "follows"}`);
  await set("#e04010", "change"); await sleep(4000);
  console.log(`[colour] after release: document ${JSON.stringify((await s.doc()).layers[0].attributes.fill) === was ? "UNCHANGED" : "written"}`);
};
