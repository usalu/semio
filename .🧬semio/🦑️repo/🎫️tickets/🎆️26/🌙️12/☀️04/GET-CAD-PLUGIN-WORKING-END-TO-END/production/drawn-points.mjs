/** 📍️ Points of the drawing that survive a change of layout. The checks name a point as it lay when the four windows of a 1400×900 page each had a drawing
 * of 700×408, from the window's head down; with the same camera a perspective view scales with the height of its drawing about its middle, so the same point of the model is found again. */
export const REFERENCE = [{ x: 0, y: 29 }, { x: 700, y: 29 }, { x: 0, y: 437 }, { x: 700, y: 437 }].map(at => ({ ...at, width: 700, height: 408 }));
const holds = (r, x, y) => x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height;
/** 🧮️ Where the reference point lies now: `drawings` are today's drawings in reading order; a point outside every reference drawing stays where it is. */
export function mapped(drawings, x, y) {
  const at = REFERENCE.findIndex(r => holds(r, x, y)), now = drawings[at];
  if (at < 0 || !now || drawings.length !== REFERENCE.length) return [x, y];
  const was = REFERENCE[at], k = now.height / was.height;
  return [now.x + now.width / 2 + (x - was.x - was.width / 2) * k, now.y + now.height / 2 + (y - was.y - was.height / 2) * k];
}
const drawingsOf = page => page.evaluate(() => innerWidth !== 1400 || innerHeight !== 900 ? [] : [...document.querySelectorAll(".semio-world-3d-host")].map(e => e.getBoundingClientRect()).filter(r => r.width && r.height)
  .map(r => ({ x: r.x, y: r.y, width: r.width, height: r.height })).sort((a, b) => Math.abs(a.y - b.y) > 40 ? a.y - b.y : a.x - b.x)).catch(() => []);
/** 🎯️ One reference point on the page as it is laid out now, for input sent past `page.mouse`. */
export const drawnPoint = async (page, x, y) => mapped(await drawingsOf(page), x, y);
/** ⚓️ Makes `page.mouse.move` and `page.mouse.click` take reference points; `page.mouse.raw` takes points read from the page itself. */
export function anchorDrawing(page) {
  const mouse = page.mouse;
  if (mouse.raw) return page;
  const raw = { move: mouse.move.bind(mouse), click: mouse.click.bind(mouse) };
  for (const way of ["move", "click"]) mouse[way] = async (x, y, options) => raw[way](...await drawnPoint(page, x, y), options);
  mouse.raw = raw;
  return page;
}

/** 🧭️ Uses a hit-tested Shape viewport point even when dock chrome has moved. */
export async function shapeViewportHits(page, reference, fallback) {
  const host = page.locator("#cad-play-shape .semio-world-3d-host");
  return host.evaluate((element, [first, alternatives]) => {
    const area = element.getBoundingClientRect();
    const points = [...alternatives.map(([x, y]) => [area.left + x * area.width, area.top + y * area.height]), first];
    return points.map(position => {
      const [hit, ...stack] = document.elementsFromPoint(...position);
      return { position, inside: !!hit && element.contains(hit) && !hit.closest("button,input,[role=button]"),
        hits: [hit, ...stack].filter(Boolean).slice(0, 4).map(node => ({
          tag: node.tagName, slot: node.getAttribute("data-slot"), pointerEvents: getComputedStyle(node).pointerEvents,
          viewport: node.closest("[data-engagement-viewport]")?.id || null,
        })) };
    });
  }, [reference, fallback]);
}

/** 🖱️ Drives a physical pointer after verifying that the Shape viewport owns the hit. */
export async function clickShapeViewport(page, reference, fallback) {
  const hits = await shapeViewportHits(page, reference, fallback);
  const point = hits.find(hit => hit.inside)?.position;
  if (!point) throw Error("No trusted pointer position reaches the Shape drawing surface: " + JSON.stringify(hits));
  await page.mouse.raw.move(...point);
  await page.waitForTimeout(350);
  await page.mouse.raw.click(...point);
  return point;
}
