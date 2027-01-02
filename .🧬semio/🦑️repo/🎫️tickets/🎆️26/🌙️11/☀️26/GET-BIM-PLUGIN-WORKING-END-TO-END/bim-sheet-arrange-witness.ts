import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

type Point = Readonly<{ x: number; y: number }>;
type Crop = Readonly<{ min: Point; max: Point }>;
type Viewport = Readonly<{ sheet: string; view: string; position: Point; scale: number; crop?: Crop | null }>;
type Snapshot = Readonly<{ viewports: Readonly<Record<string, Viewport>> }>;
type Rect = Readonly<{ left: number; top: number; right: number; bottom: number }>;

/** 📐 Binds independently observed paper corners to its known dimensions without assuming camera framing. */
export function sheetPaperMappingV1(corners: readonly Point[], paper: readonly [number, number], surface: Rect) {
  assert.equal(corners.length, 4, "Expected four observed paper corners");
  assert.ok([...paper, surface.left, surface.top, surface.right, surface.bottom, ...corners.flatMap(p => [p.x, p.y])].every(Number.isFinite), "Nonfinite paper calibration");
  const [a, b, c, d] = corners;
  const [width, height] = paper;
  assert.ok(a && b && c && d && width > 0 && height > 0 && surface.right > surface.left && surface.bottom > surface.top, "Invalid paper calibration");
  const x = (b.x - a.x) / width, y = (d.y - a.y) / height;
  const tolerance = 1.5;
  assert.ok(x > 0 && y > 0 && Math.abs(x - y) * Math.max(width, height) <= tolerance &&
    Math.abs(b.y - a.y) <= tolerance && Math.abs(d.x - a.x) <= tolerance &&
    Math.abs(c.x - b.x) <= tolerance && Math.abs(c.y - d.y) <= tolerance &&
    corners.every(p => p.x >= surface.left && p.x <= surface.right && p.y >= surface.top && p.y <= surface.bottom),
    "Paper corners do not define one visible uniform unrotated mapping");
  const scale = (x + y) / 2;
  return Object.freeze({ scale, project(point: Point): Point {
    assert.ok(Number.isFinite(point.x) && Number.isFinite(point.y) && point.x >= 0 && point.x <= width && point.y >= 0 && point.y <= height, "Paper point is out of bounds");
    return { x: a.x + point.x * scale, y: a.y + point.y * scale };
  } });
}

/** 🪪 Requires exact crop custody, one changed selected viewport and durable scaled state. */
export function sheetCroppedArrangeWitnessV1(before: Snapshot, after: Snapshot, reopened: Snapshot, id: string, selected: readonly string[]) {
  const prior = before.viewports[id], current = after.viewports[id], saved = reopened.viewports[id];
  assert.deepEqual(selected, [id], "The exact viewport must be selected");
  assert.ok(prior && current && saved && prior.crop && Number.isSafeInteger(prior.scale) && Number.isSafeInteger(current.scale), "Missing cropped viewport");
  assert.ok(prior.scale !== current.scale && current.scale >= 1 && current.scale <= 1000, "Arrange did not change scale");
  assert.ok(current.sheet === prior.sheet && current.view === prior.view && isDeepStrictEqual(current.position, prior.position) &&
    isDeepStrictEqual(current.crop, prior.crop), "Arrange changed viewport custody");
  assert.ok(isDeepStrictEqual(saved, current), "Reopened viewport differs from the arranged viewport");
  const other = (snapshot: Snapshot) => Object.fromEntries(Object.entries(snapshot.viewports).filter(([key]) => key !== id));
  assert.ok(isDeepStrictEqual(other(before), other(after)) && isDeepStrictEqual(other(after), other(reopened)), "Arrange changed another viewport");
  return { id, beforeScale: prior.scale, afterScale: current.scale, crop: prior.crop };
}

/** 🖼️ Detects a uniquely bounded white paper rectangle against a contrasting canvas background. */
export function sheetPaperPixelsV1(data: Uint8ClampedArray, width: number, height: number, paper: readonly [number, number]): readonly [{x:number;y:number},{x:number;y:number},{x:number;y:number},{x:number;y:number}] {
  if (!Number.isInteger(width) || !Number.isInteger(height) || width < 40 || height < 40 || data.length !== width * height * 4 || !(paper[0] > 0 && paper[1] > 0)) throw Error("Invalid paper image");
  const white = (x: number, y: number) => { const i = (y * width + x) * 4; return data[i]! >= 245 && data[i + 1]! >= 245 && data[i + 2]! >= 245 && data[i + 3]! >= 250; };
  const found: {x0:number;x1:number;y0:number;y1:number}[] = [];
  for (let y = 2; y < height - 2; y++) {
    for (let x = 1; x < width - 1;) {
      if (!white(x, y)) { x++; continue; }
      const x0 = x; while (x < width && white(x, y)) x++;
      const x1 = x - 1, w = x1 - x0 + 1;
      if (x0 < 2 || x1 >= width - 2 || w < width * 0.2) continue;
      const column = x0 + Math.max(2, Math.floor(w * 0.01));
      let y0 = y, y1 = y;
      while (y0 > 0 && white(column, y0 - 1)) y0--;
      while (y1 < height - 1 && white(column, y1 + 1)) y1++;
      const h = y1 - y0 + 1;
      if (y0 < 2 || y1 >= height - 2 || Math.abs(w / h - paper[0] / paper[1]) > 0.025 || h < height * 0.2) continue;
      if ([0.2,0.5,0.8].some(f => !white(Math.round(x0+w*f), y0+2) || !white(Math.round(x0+w*f), y1-2))) continue;
      found.push({x0,x1,y0,y1});
    }
  }
  if (!found.length) throw Error("No contrast-bounded paper rectangle");
  found.sort((a,b) => (b.x1-b.x0)*(b.y1-b.y0) - (a.x1-a.x0)*(a.y1-a.y0));
  const best = found[0]!;
  if (found.some(row => Math.abs(row.x0-best.x0)>2 || Math.abs(row.x1-best.x1)>2 || Math.abs(row.y0-best.y0)>2 || Math.abs(row.y1-best.y1)>2)) throw Error("Ambiguous paper rectangles");
  return [{x:best.x0,y:best.y0},{x:best.x1,y:best.y0},{x:best.x1,y:best.y1},{x:best.x0,y:best.y1}];
}

/** 🔎 Counts changed raster pixels only near the independently predicted held frame corner. */
export function sheetChangedNearV1(before: Uint8ClampedArray, after: Uint8ClampedArray, width: number, height: number, point: {x:number;y:number}, radius: number): number {
  if (!Number.isInteger(width) || !Number.isInteger(height) || width<1 || height<1 || before.length!==width*height*4 || after.length!==before.length || !Number.isFinite(point.x) || !Number.isFinite(point.y) || !Number.isInteger(radius) || radius<1 || point.x-radius<0 || point.y-radius<0 || point.x+radius>=width || point.y+radius>=height) throw Error("Invalid held frame region");
  let changed=0;
  for(let y=Math.floor(point.y-radius);y<=Math.ceil(point.y+radius);y++)for(let x=Math.floor(point.x-radius);x<=Math.ceil(point.x+radius);x++){
    const i=(y*width+x)*4;
    if(Math.abs(before[i]!-after[i]!)+Math.abs(before[i+1]!-after[i+1]!)+Math.abs(before[i+2]!-after[i+2]!)>=60)changed++;
  }
  return changed;
}

/** 🔵 Requires the outward quadrant of the five-pixel handle arc, beyond the blue frame edges. */
export function sheetHandleArcV1(data: Uint8ClampedArray, width:number, height:number, point:{x:number;y:number}, pixelRatio:number): boolean {
  if (!Number.isInteger(width) || !Number.isInteger(height) || data.length!==width*height*4 || !Number.isFinite(point.x) || !Number.isFinite(point.y) || !Number.isFinite(pixelRatio) || pixelRatio<0.5 || pixelRatio>4) throw Error("Invalid handle raster");
  let blue=0;
  const bound=Math.ceil(6*pixelRatio);
  for(let dy=Math.ceil(1.5*pixelRatio);dy<=bound;dy++)for(let dx=Math.ceil(1.5*pixelRatio);dx<=bound;dx++){
    const distance=Math.hypot(dx,dy)/pixelRatio;
    if(distance<3 || distance>6)continue;
    const x=Math.round(point.x)+dx,y=Math.round(point.y)+dy;
    if(x<0 || y<0 || x>=width || y>=height)continue;
    const i=(y*width+x)*4,r=data[i]!,g=data[i+1]!,b=data[i+2]!;
    if(b>150 && b>r*1.25 && g>r*1.4)blue++;
  }
  return blue>=Math.max(2,Math.floor(pixelRatio*pixelRatio));
}

type PointerWitness = Readonly<{ kind: "down" | "move" | "up" | "cancel"; pointer: number; buttons: number; trusted: boolean; onSheet: boolean }>;
/** 🖱️ Proves a trusted same-pointer press and move remain held over the exact Sheet. */
export function sheetHeldPointerWitnessV1(events: readonly PointerWitness[]): void {
  if (events.length<2 || events.length>64) throw Error("Missing bounded held-pointer evidence");
  const first=events[0]!;
  if (first.kind!=="down" || !first.trusted || !first.onSheet || (first.buttons & 1)!==1 || !Number.isInteger(first.pointer)) throw Error("Invalid Sheet pointer press");
  let moved=false;
  for(const event of events.slice(1)){
    if(!event.trusted || !event.onSheet || event.pointer!==first.pointer || (event.buttons & 1)!==1 || event.kind!=="move") throw Error("Sheet pointer was released or changed");
    moved=true;
  }
  if(!moved)throw Error("No held Sheet pointer movement");
}

/** 📐 Requires the observed paper frame to stay fixed throughout the held gesture. */
export function sheetPaperStillV1(before: readonly Point[], after: readonly Point[], tolerance = 1.5): void {
  if(before.length!==4 || after.length!==4 || !Number.isFinite(tolerance) || tolerance<0 ||
    before.some((p,i)=>!Number.isFinite(p.x) || !Number.isFinite(p.y) || !Number.isFinite(after[i]?.x) || !Number.isFinite(after[i]?.y) || Math.hypot(p.x-after[i]!.x,p.y-after[i]!.y)>tolerance))
    throw Error("Sheet paper moved during the held gesture");
}
