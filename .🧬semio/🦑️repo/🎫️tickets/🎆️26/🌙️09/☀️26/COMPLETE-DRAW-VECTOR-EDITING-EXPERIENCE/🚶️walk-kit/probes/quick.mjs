/** 🔬️ Shapes one right after the other with no pause at all: two, ten times; then ten, five times. Every gesture must become a layer. PAIRS and RUNS change the counts. */
export default async s => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const boxes = n => Array.from({ length: n }, (_, i) => { const x = 0.2 + (i % 5) * 0.1, y = 0.25 + Math.floor(i / 5) * 0.2; return [[x, y], [x + 0.07, y + 0.12]]; });
  const gesture = async ([from, to]) => { const start = await s.at(from), end = await s.at(to); await s.page.mouse.move(...start); await s.page.mouse.down(); await s.page.mouse.move(...end, { steps: 6 }); await s.page.mouse.up(); };
  let lost = 0;
  for (const [label, count, times] of [["two", 2, Number(process.env.PAIRS ?? 10)], ["ten", 10, Number(process.env.RUNS ?? 5)]]) for (let turn = 1; turn <= times; turn++) {
    await s.goto(); await s.blank(); await s.key("r"); await sleep(1500);
    const all = boxes(count);
    await s.clear(...await Promise.all(all.flat().map(s.at)));
    const mark = s.warnings.length;
    for (const box of all) await gesture(box);
    await sleep(count === 2 ? 5000 : 9000);
    const got = (await s.doc()).layers.length;
    lost += Math.max(0, count - got);
    console.log(`[quick] ${label} ${turn}: ${got} of ${count} ${s.warnings.slice(mark).filter(w => /refused|stalled|unconfirmed|fault/i.test(w) && !/setCamera/.test(w)).join(" / ").slice(0, 200)}`);
  }
  console.log(`[quick] lost gestures: ${lost}`);
};
