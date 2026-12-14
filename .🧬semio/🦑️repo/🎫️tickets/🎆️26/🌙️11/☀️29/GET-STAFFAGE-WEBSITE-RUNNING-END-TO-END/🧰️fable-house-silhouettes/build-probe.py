"""🔬 Builds the silhouette probe in a scratch folder: a copy of the staffage silhouette module (imports made absolute) that also records where the boundary distance exceeds a fraction of the limit and can dump a crop of the two masks, next to `where.ts` and `solid.ts` of this folder. `python3 build-probe.py <scratch folder>`; then `bun <scratch>/where.ts <asset file> <scale>[:<view>] ...` (FRACTION, TOP, POSE, DUMP=x,y,half and DUMPOUT=<ppm> in the environment) and `bun <scratch>/solid.ts <asset file> <scale> <view> <solid id prefix> <from> <to> <steps>`."""
import os, re, sys

here = os.path.dirname(os.path.abspath(__file__))
staffage = os.path.normpath(os.path.join(here, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"))
base = staffage + "/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/"
out = sys.argv[1]
os.makedirs(out, exist_ok=True)
s = open(base + "🟦️.ts", encoding="utf8").read()
s = re.sub(r'from "(\.[^"]+)"', lambda m: 'from "' + os.path.normpath(base + m.group(1)) + '"', s)


def patch(old, new):
    global s
    assert s.count(old) == 1, old[:60]
    s = s.replace(old, new)


patch("""    const count = (k: number, d: number): void => {
      worst = Math.max(worst, d);""", """    const count = (k: number, d: number): void => {
      worst = Math.max(worst, d);
      if (d * cell > (globalThis as any).__limit) (globalThis as any).__far.push({ k, d: d * cell, dir: from === ba ? "drawn-edge-far-from-volume" : "volume-edge-far-from-drawn" });""")
patch("  const hausdorffM = spread.maxM;\n", """  const hausdorffM = spread.maxM;
  for (const f of (globalThis as any).__far.splice(0)) (globalThis as any).__hits.push({ x: box.minX + (f.k % volume.width + 0.5) * cell, y: box.minY + (Math.floor(f.k / volume.width) + 0.5) * cell, d: f.d, dir: f.dir, view, coarse: cells !== undefined });
  {
    const dump = (globalThis as any).__dump as { x: number; y: number; h: number; view: string; out: string } | undefined;
    if (dump !== undefined && dump.view === view && cells === undefined) {
      const inCore = window === undefined || (dump.x >= window.core.minX && dump.x < window.core.maxX && dump.y >= window.core.minY && dump.y < window.core.maxY);
      if (inCore) {
        const i0 = Math.max(0, Math.floor((dump.x - dump.h - box.minX) / cell)), i1 = Math.min(volume.width, Math.ceil((dump.x + dump.h - box.minX) / cell));
        const j0 = Math.max(0, Math.floor((dump.y - dump.h - box.minY) / cell)), j1 = Math.min(volume.height, Math.ceil((dump.y + dump.h - box.minY) / cell));
        const [w, h] = [i1 - i0, j1 - j0];
        const k = Math.max(1, Math.floor(700 / Math.max(w, h)));
        const img = new Uint8Array(w * k * h * k * 3);
        for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
          const src = (j0 + j) * volume.width + (i0 + i);
          const [a, b] = [drawnMask[src]!, reference3d[src]!];
          const rgb = a && b ? [170, 170, 170] : a ? [230, 40, 40] : b ? [40, 80, 230] : [255, 255, 255];
          for (let dj = 0; dj < k; dj++) for (let di = 0; di < k; di++) { const o = (((h - 1 - j) * k + dj) * w * k + i * k + di) * 3; img[o] = rgb[0]!; img[o + 1] = rgb[1]!; img[o + 2] = rgb[2]!; }
        }
        require("node:fs").writeFileSync(dump.out, Buffer.concat([Buffer.from(`P6\\n${w * k} ${h * k}\\n255\\n`), Buffer.from(img)]));
        console.log("dumped", dump.out, w * k, h * k, "cell", cell, "x", box.minX + i0 * cell, box.minX + i1 * cell, "y", box.minY + j0 * cell, box.minY + j1 * cell);
      }
    }
  }
""")
open(os.path.join(out, "sil.ts"), "w", encoding="utf8").write(s)
for name in ("where.ts", "solid.ts", "near.ts"):
    open(os.path.join(out, name), "w", encoding="utf8").write(open(os.path.join(here, name), encoding="utf8").read().replace("__STAFFAGE__", staffage))
print("probe in", out)
