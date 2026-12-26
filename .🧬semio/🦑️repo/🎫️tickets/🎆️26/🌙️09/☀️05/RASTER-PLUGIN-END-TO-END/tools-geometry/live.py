f='🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts'
s=open(f,encoding='utf-8').read()
def edit(old,new):
    global s
    assert s.count(old)==1,(old[:60],s.count(old)); s=s.replace(old,new)
edit('if (from >= this.bottom) {\n      this.columns.fill(0);','if (from >= this.bottom || from < this.top || to < this.bottom) {\n      this.columns.fill(0);')
a=s.index('export class BrushJob {')
head,body=s[:a],s[a:]
def inner(old,new):
    global body
    assert body.count(old)>=1,old[:60]; body=body.replace(old,new,1)
inner('  private readonly pixels: Uint8Array;\n','  private readonly pixels: Uint8Array;\n  private readonly original: Uint8Array;\n')
inner('    this.pixels = own.slice();\n','    this.original = own;\n    this.pixels = own.slice();\n')
inner('  advance(maximumPixels','''  /** 👣️ Stamps one further dab of a stroke in flight and repaints from the original pixels what it raised: the samples then
   * equal those of a job over every dab stamped so far. `null` when it raised nothing. */
  extend(dab: Dab): PixelRect | null {
    const box = dabBox(dab, this.stroke.size, this.image.width, this.image.height);
    const area = box && intersect(box, this.rect);
    if (!area) return null;
    let left = Infinity, top = Infinity, right = -1, bottom = -1;
    for (let y = area.y; y < area.y + area.height; y++) {
      for (let x = area.x; x < area.x + area.width; x++) {
        const at = (y - this.rect.y) * this.rect.width + x - this.rect.x;
        const coverage = dabCoverage(dab, this.stroke.size, this.stroke.hardness, x, y);
        if (coverage <= this.mask[at]!) continue;
        this.mask[at] = coverage;
        for (let c = at * 4; c < at * 4 + 4; c++) this.pixels[c] = this.original[c]!;
        this.paint(at);
        left = Math.min(left, x); top = Math.min(top, y); right = Math.max(right, x); bottom = Math.max(bottom, y);
      }
    }
    return right < 0 ? null : { x: left, y: top, width: right - left + 1, height: bottom - top + 1 };
  }
  /** ↩️ Forgets the stamps over `rect`, a part of this job's window. */
  forget(rect: PixelRect): void {
    for (let y = rect.y; y < rect.y + rect.height; y++) {
      const from = (y - this.rect.y) * this.rect.width + rect.x - this.rect.x;
      this.mask.fill(0, from, from + rect.width);
      this.pixels.set(this.original.subarray(from * 4, (from + rect.width) * 4), from * 4);
    }
  }
  /** 🪟️ The samples as painted so far. */
  current(): Uint8Array {
    return this.pixels;
  }
  advance(maximumPixels''')
s=head+body
edit('  get steps(): number { return this.dabs.length - 1; }','''  get steps(): number { return this.dabs.length - 1; }
  /** ➕️ The next stamp of a stroke in flight. */
  follow(dab: Dab): void { this.dabs.push(dab); }''')
s+='''
/** 👣️ A retouch stroke in flight over a whole layer, one point at a time, by the released kernels themselves: `pixels`
 * holds what releasing the stroke now would write, and a point costs its own stamps. */
export class LiveRetouch {
  readonly pixels: Uint8Array;
  private readonly brush: Omit<Stroke, "points">;
  private readonly image: { width: number; height: number };
  private readonly original: Uint8Array;
  private readonly selection?: Uint8Array;
  private readonly job?: BrushJob;
  private trail: DabTrail;
  private smudge?: SmudgeStroke;
  private touched: PixelRect | null = null;

  constructor(retouch: Retouch, brush: Omit<Stroke, "points">, image: { width: number; height: number }, original: Uint8Array, selection?: Uint8Array) {
    this.brush = brush;
    this.image = image;
    this.original = original;
    this.selection = selection;
    this.trail = new DabTrail(brush.size);
    if (retouch.kind === "smudge") {
      this.pixels = original.slice();
      return;
    }
    const full = { x: 0, y: 0, width: image.width, height: image.height };
    const source = retouch.kind === "clone" || retouch.kind === "heal" ? moved(original, image, retouch.offset) : undefined;
    this.job = new BrushJob(retouch, { ...brush, points: [[0, 0]] }, image, full, original, source, selection);
    this.pixels = this.job.current();
  }

  /** ✍️ Appends a point in sixteenths of a pixel; answers the rectangle whose pixels may have changed, or `null`. */
  extend(point: readonly [number, number]): PixelRect | null {
    let changed: PixelRect | null = null;
    for (const dab of this.trail.extend(point)) {
      const rect = this.job ? this.job.extend(dab) : this.drag(dab);
      if (rect) changed = changed ? union(changed, rect) : rect;
    }
    if (changed) this.touched = this.touched ? union(this.touched, changed) : changed;
    return changed;
  }

  /** ↩️ Returns every pixel to the original; answers the rectangle that changed back. */
  reset(): PixelRect | null {
    const touched = this.touched;
    this.trail = new DabTrail(this.brush.size);
    this.smudge = undefined;
    this.touched = null;
    if (!touched) return null;
    if (this.job) this.job.forget(touched);
    else paste(this.pixels, this.image.width, touched, cut(this.original, this.image.width, touched));
    return touched;
  }

  private drag(dab: Dab): PixelRect | null {
    if (!this.smudge) {
      this.smudge = new SmudgeStroke({ ...this.brush, points: [[dab[0], dab[1]]] }, this.image);
      return null;
    }
    this.smudge.follow(dab);
    const step = this.smudge.steps - 1, rect = this.smudge.window(step);
    if (!rect) return null;
    const window = cut(this.pixels, this.image.width, rect);
    this.smudge.apply(step, window, this.selection && cut(this.selection, this.image.width, rect, 1));
    paste(this.pixels, this.image.width, rect, window);
    return rect;
  }
}

function cut(samples: Uint8Array, width: number, rect: PixelRect, channels = 4): Uint8Array {
  const out = new Uint8Array(rect.width * rect.height * channels);
  for (let row = 0; row < rect.height; row++) {
    const from = ((rect.y + row) * width + rect.x) * channels;
    out.set(samples.subarray(from, from + rect.width * channels), row * rect.width * channels);
  }
  return out;
}

function paste(samples: Uint8Array, width: number, rect: PixelRect, window: Uint8Array): void {
  for (let row = 0; row < rect.height; row++) samples.set(window.subarray(row * rect.width * 4, (row + 1) * rect.width * 4), ((rect.y + row) * width + rect.x) * 4);
}

/** 📤️ [`cloneSource`] of a whole image: the samples `offset` away from each pixel, zero outside. */
function moved(samples: Uint8Array, image: { width: number; height: number }, offset: readonly [number, number]): Uint8Array {
  const out = new Uint8Array(samples.length), [dx, dy] = offset;
  const left = Math.max(0, -dx), right = Math.min(image.width, image.width - dx);
  if (right <= left) return out;
  for (let y = Math.max(0, -dy); y < Math.min(image.height, image.height - dy); y++) {
    const from = ((y + dy) * image.width + left + dx) * 4;
    out.set(samples.subarray(from, from + (right - left) * 4), (y * image.width + left) * 4);
  }
  return out;
}
'''
open(f,'w',encoding='utf-8').write(s)
