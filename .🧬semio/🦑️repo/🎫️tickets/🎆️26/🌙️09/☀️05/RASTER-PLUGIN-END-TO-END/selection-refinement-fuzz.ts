type Op = "grow" | "shrink" | "feather";
function refine(src: Uint8Array, W: number, H: number, op: Op, r: number) {
  let l = W, t = H, rr = 0, b = 0;
  src.forEach((v, i) => { if (v) { l = Math.min(l, i % W); rr = Math.max(rr, i % W + 1); t = Math.min(t, i / W | 0); b = Math.max(b, (i / W | 0) + 1); } });
  const reach = (Math.max(r, 1) - 1) >> 1, margin = op === "grow" ? r : op === "shrink" ? 1 : 3 * (reach + 1), passes = op === "feather" ? 6 : 2;
  l -= margin; t -= margin; rr += margin; b += margin;
  if (op !== "feather") { l = Math.max(0, l); t = Math.max(0, t); rr = Math.min(W, rr); b = Math.min(H, b); }
  const C = rr - l, R = b - t, x0 = (i: number) => l + i % C, y0 = (i: number) => t + (i / C | 0);
  const plane = Array.from({ length: C * R }, (_, i) => src[Math.min(H - 1, Math.max(0, y0(i))) * W + Math.min(W - 1, Math.max(0, x0(i)))] * 257);
  const n = (2 * reach + 1) * Math.max(0, r * r - 4 * reach * (reach + 1)), d = 2 * (12 * (reach + 1) ** 2 - r * r), alpha = Math.floor((n * 65536 + (d >> 1)) / d);
  for (let p = 0; p < passes; p++) {
    const vertical = p >= passes / 2, lines = vertical ? C : R, len = vertical ? R : C, stride = vertical ? C : 1;
    for (let line = 0; line < lines; line++) {
      const base = vertical ? line : line * C, x = Array.from({ length: len }, (_, i) => plane[base + i * stride]), c = (i: number) => x[Math.min(len - 1, Math.max(0, i))];
      for (let o = 0; o < len; o++) {
        let v: number;
        if (op === "feather") {
          let sum = 0; for (let j = o - reach; j <= o + reach; j++) sum += c(j);
          const den = (2 * reach + 1) * 65536 + 2 * alpha;
          v = Math.floor((sum * 65536 + alpha * (c(o - reach - 1) + c(o + reach + 1)) + Math.floor(den / 2)) / den);
        } else v = Math[op === "grow" ? "max" : "min"](...x.slice(Math.max(0, o - r), o + r + 1));
        plane[base + o * stride] = v;
      }
    }
  }
  const out = src.slice(); plane.forEach((v, i) => { if (x0(i) >= 0 && y0(i) >= 0 && x0(i) < W && y0(i) < H) out[y0(i) * W + x0(i)] = Math.floor((v + 128) / 257); }); return out;
}

function machine(cov: Uint8Array, W: number, H: number, op: Op, r: number, budget: number) {
  let bl = W, bt = H, br = 0, bb = 0;
  cov.forEach((v, i) => { if (v) { bl = Math.min(bl, i % W); br = Math.max(br, i % W + 1); bt = Math.min(bt, i / W | 0); bb = Math.max(bb, (i / W | 0) + 1); } });
  const reach = (Math.max(r, 1) - 1) >> 1, margin = op === "grow" ? r : op === "shrink" ? 1 : 3 * (reach + 1), passes = op === "feather" ? 6 : 2;
  let l = bl - margin, t = bt - margin, rr = br + margin, b = bb + margin;
  if (op !== "feather") { l = Math.max(0, l); t = Math.max(0, t); rr = Math.min(W, rr); b = Math.min(H, b); }
  const columns = rr - l, rows = b - t, area = columns * rows;
  const ringCap = (len: number) => Math.min(len, op === "feather" ? 2 * reach + 3 : 2 * r + 1);
  const ring = new Array(Math.max(ringCap(columns), ringCap(rows))).fill(0), plane: number[] = [];
  const n = (2 * reach + 1) * Math.max(0, r * r - 4 * reach * (reach + 1)), d = 2 * (12 * (reach + 1) ** 2 - r * r), alpha = Math.floor((n * 65536 + Math.floor(d / 2)) / d);
  let stage = 0, pass = 0, line = 0, cursor = 0, out = 0, loaded = 0, primed = 0, head = 0, held = 0, sum = 0, completed = 0;
  const pos = (i: number) => [l + i % columns, t + (i / columns | 0)];
  const emit = (i: number, v: number) => { plane[i] = v; out++; completed++; };
  const step = () => {
    if (stage === 0) { const [x, y] = pos(cursor); plane.push(cov[Math.min(H - 1, Math.max(0, y)) * W + Math.min(W - 1, Math.max(0, x))] * 257); cursor++; completed++; if (cursor === area) { cursor = 0; stage = 1; } return; }
    if (stage === 2) { const [x, y] = pos(cursor); if (x >= 0 && y >= 0 && x < W && y < H) cov[y * W + x] = Math.floor((plane[cursor] + 128) / 257); cursor++; completed++; if (cursor === area) stage = 3; return; }
    const vertical = pass >= passes / 2, lines = vertical ? columns : rows, length = vertical ? rows : columns, stride = vertical ? columns : 1, base = vertical ? line : line * columns;
    const capacity = ring.length;
    if (op === "feather") box(); else extreme();
    if (out === length) { out = 0; loaded = 0; primed = 0; head = 0; held = 0; sum = 0; line++; if (line === lines) { line = 0; pass++; if (pass === passes) stage = 2; } }
    function extreme() {
      if (held > 0 && Math.floor(ring[head] / 65536) + r < out) { head = (head + 1) % capacity; held--; return; }
      if (loaded < length && loaded <= out + r) {
        const value = plane[base + loaded * stride];
        if (held > 0) { const back = ring[(head + held - 1) % capacity] % 65536; if (op === "grow" ? back <= value : back >= value) { held--; return; } }
        if (held >= capacity) throw new Error("ring overflow");
        ring[(head + held) % capacity] = loaded * 65536 + value; held++; loaded++; return;
      }
      emit(base + out * stride, ring[head] % 65536);
    }
    function box() {
      if (loaded <= Math.min(out + reach + 1, length - 1)) { ring[loaded % capacity] = plane[base + loaded * stride]; loaded++; return; }
      if (primed <= 2 * reach) { sum += ring[Math.min(Math.max(0, primed - reach), length - 1) % capacity]; primed++; return; }
      const sample = (i: number) => ring[Math.min(i, length - 1) % capacity];
      const before = sample(Math.max(0, out - (reach + 1))), first = sample(Math.max(0, out - reach)), after = sample(out + reach + 1);
      const den = (2 * reach + 1) * 65536 + 2 * alpha;
      const value = Math.floor((sum * 65536 + alpha * (before + after) + Math.floor(den / 2)) / den);
      sum = sum + after - first;
      emit(base + out * stride, value);
    }
  };
  let turns = 0;
  while (stage < 3) { for (let w = 0; w < budget && stage < 3; w++) step(); if (++turns > 1e7) throw new Error("stuck"); }
  if (completed !== area * (passes + 2)) throw new Error("progress " + completed);
  return cov;
}
let seed = 7; const rnd = (n: number) => (seed = (seed * 1103515245 + 12345) % 2147483648) % n;
for (let i = 0; i < 6000; i++) {
  const W = 1 + rnd(14), H = 1 + rnd(14), v = new Uint8Array(W * H), op = (["grow", "shrink", "feather"] as Op[])[i % 3], r = 1 + rnd(i % 7 === 0 ? 40 : 9);
  const mode = rnd(3); for (let k = 0; k < v.length; k++) v[k] = mode === 0 ? 255 : mode === 1 ? (rnd(4) ? 0 : rnd(256)) : rnd(256);
  if (!v.some(Boolean)) v[0] = 1;
  const want = refine(v, W, H, op, r), got = machine(v.slice(), W, H, op, r, 1 + rnd(50));
  if (want.join() !== got.join()) { console.log("MISMATCH", i, W, H, op, r, v.join(), want.join(), got.join()); process.exit(1); }
  if (mode === 0 && want.some((x) => x !== 255)) { console.log("full not invariant", W, H, op, r); process.exit(1); }
}
console.log("state machine matches brute force in 6000 cases");
