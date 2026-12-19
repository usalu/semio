/** 📏️ The two seam rules of the Semio idiom as one pure function over drawn boxes, so the page (`📐️audit.mjs`, boxes read with `getBoundingClientRect`) and the Playwright twin (`🏃️run.mjs`, the same boxes read with `boundingBox`) judge with the same code. The function is serialised into the page: it has no free variables.
 *
 * `float`: two boxes that each draw a border, a hairline or a fill, facing each other with a distance of more than `flush` and less than `pad` (siblings, or a box and the edge of the drawn box that contains it, with nothing between them). They must sit flush or be clearly apart as content.
 * `double`: two drawn borders or hairlines that are parallel, overlap in extent and lie more than `seam` and at most `wide` px apart, where there must be one shared line.
 *
 * @see ./📐️audit.mjs
 * @see https://playwright.dev/docs/api/class-locator#locator-bounding-box
 */
export function judge(drawn, pad, flush, wide, seam) {
  const hundredth = (v) => Math.round(v * 100) / 100;
  const boxes = drawn.map((b) => ({ ...b, x: hundredth(b.x), y: hundredth(b.y), w: hundredth(b.w), h: hundredth(b.h) }));
  const out = { float: [], double: [] };
  const by = new Map(boxes.map((b) => [b.i, b]));
  const under = (a, b) => { for (let k = by.get(a.p); k; k = by.get(k.p)) if (k === b) return true; return false; };
  const related = (a, b) => a === b || under(a, b) || under(b, a);
  const span = (a0, a1, b0, b1) => Math.min(a1, b1) - Math.max(a0, b0);
  const apart = (d) => d > flush && d < pad - 0.25;
  const empty = (a, b, x0, y0, x1, y1) => !boxes.some((c) => c !== a && c !== b && !under(a, c) && !under(b, c) && !under(c, a) && span(c.x, c.x + c.w, x0, x1) > 1 && span(c.y, c.y + c.h, y0, y1) > 1);
  const say = (d) => d.toFixed(1);
  for (const b of boxes) {
    const parent = by.get(b.p);
    if (!parent || b.s !== parent.s || b.o !== parent.o) continue;
    const w = parent.bw;
    const gaps = [[b.x - parent.x - w[3], parent.x + w[3], b.y, b.x, b.y + b.h], [parent.x + parent.w - w[1] - b.x - b.w, b.x + b.w, b.y, parent.x + parent.w - w[1], b.y + b.h], [b.y - parent.y - w[0], b.x, parent.y + w[0], b.x + b.w, b.y], [parent.y + parent.h - w[2] - b.y - b.h, b.x, b.y + b.h, b.x + b.w, parent.y + parent.h - w[2]]];
    gaps.forEach(([d, x0, y0, x1, y1], side) => {
      if (apart(d) && empty(b, parent, x0, y0, x1, y1)) out.float.push(`${b.n} sits ${say(d)}px inside ${parent.n} (${["left", "right", "top", "bottom"][side]})`);
    });
  }
  for (const a of boxes) for (const b of boxes) {
    if (related(a, b) || a.s !== b.s || a.o !== b.o || a.p !== b.p) continue;
    const across = b.x - (a.x + a.w), below = b.y - (a.y + a.h);
    if (apart(across) && span(a.y, a.y + a.h, b.y, b.y + b.h) > 1 && empty(a, b, a.x + a.w, Math.max(a.y, b.y), b.x, Math.min(a.y + a.h, b.y + b.h))) out.float.push(`${a.n} and ${b.n} are ${say(across)}px apart`);
    if (apart(below) && span(a.x, a.x + a.w, b.x, b.x + b.w) > 1 && empty(a, b, Math.max(a.x, b.x), a.y + a.h, Math.min(a.x + a.w, b.x + b.w), b.y)) out.float.push(`${a.n} and ${b.n} are ${say(below)}px apart`);
  }
  const lines = boxes.filter((b) => b.line);
  const edges = (b) => [["v", b.x, b.y, b.y + b.h], ["v", b.x + b.w, b.y, b.y + b.h], ["h", b.y, b.x, b.x + b.w], ["h", b.y + b.h, b.x, b.x + b.w]];
  lines.forEach((a, k) => lines.slice(k + 1).forEach((b) => {
    if (a.s !== b.s || a.o !== b.o) return;
    for (const [oa, at, a0, a1] of edges(a)) for (const [ob, bt, b0, b1] of edges(b)) {
      const d = Math.abs(at - bt);
      if (oa === ob && d > seam && d <= wide && span(a0, a1, b0, b1) > 1) out.double.push(`${a.n} and ${b.n} draw ${oa === "v" ? "vertical" : "horizontal"} lines ${say(d)}px apart`);
    }
  }));
  return { float: [...new Set(out.float)], double: [...new Set(out.double)] };
}
