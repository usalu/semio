/** 🔬️ Act at once: open a blank drawing, take the rectangle tool by key (WAY=key) or by a click (WAY=click) with no settle time, draw, and judge by the export. */
export default async (s, { a }) => {
  const way = process.env.WAY ?? "key", started = Date.now();
  await s.blank();
  if (way === "key") await s.key("r");
  else await (await s.button("shapeRect")).click();
  await s.drag(...a);
  const acted = Date.now() - started;
  await new Promise(resolve => setTimeout(resolve, 10000));
  const document = await s.doc();
  const refused = s.warnings.filter(line => /refused|stalled|unconfirmed/.test(line)).join(" || ").slice(0, 300);
  console.log(`[atonce] ${way} ${document.layers.length === 1 ? "drawn" : `LOST (${document.layers.length} layers)`} acted ${acted} ms ${refused}`);
  if (document.layers.length !== 1) throw Error(`the rectangle drawn at once is missing${refused ? `: ${refused}` : ""}`);
};
