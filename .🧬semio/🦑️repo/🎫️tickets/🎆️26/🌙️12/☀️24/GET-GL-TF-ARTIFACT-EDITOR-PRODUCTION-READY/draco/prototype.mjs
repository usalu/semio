/** 🧪️ Ticket-local twin of the Rust Draco decoder, used to check the reading of the bitstream specification against draco3d. */
export class Refusal extends Error {}
const fail = (why) => { throw new Refusal(why); };
let limit = 0, held = 0, peak = 0;
/** 💰️ The twin of `Budget`: the same claims and releases, at the same places with the same native sizes. */
const charge = (count, size) => { const bytes = count * size; if (bytes > limit - held) fail("too large"); held += bytes; peak = Math.max(peak, held); return bytes; };
const release = (bytes) => { held = Math.max(0, held - bytes); };
const put = (array, index, value) => { if (!(index >= 0 && index < array.length)) fail("index"); array[index] = value; };
const get = (array, index) => { if (!(index >= 0 && index < array.length)) fail("index"); return array[index]; };
const NONE = -1;

class Reader {
  constructor(bytes) { this.bytes = bytes; this.at = 0; }
  take(n) { if (n < 0 || this.at + n > this.bytes.length) fail("truncated"); const out = this.bytes.subarray(this.at, this.at + n); this.at += n; return out; }
  u8() { return this.take(1)[0]; }
  i8() { return (this.u8() << 24) >> 24; }
  le(n) { const b = this.take(n); let v = 0; for (let i = n - 1; i >= 0; i--) v = v * 256 + b[i]; return v; }
  u16() { return this.le(2); }
  u32() { return this.le(4); }
  i32() { return this.le(4) | 0; }
  f32() { const b = this.take(4); return new DataView(b.buffer, b.byteOffset, 4).getFloat32(0, true); }
  varint() { let v = 0, scale = 1; for (let i = 0; i < 10; i++) { const b = this.u8(); v += (b & 127) * scale; if (b < 128) return v; scale *= 128; } return fail("varint"); }
}

class Bits {
  constructor(bytes) { this.bytes = bytes; this.bit = 0; }
  read(n) { let v = 0; for (let i = 0; i < n; i++) { const byte = this.bit >> 3; if (byte >= this.bytes.length) fail("bits"); v |= ((this.bytes[byte] >> (this.bit & 7)) & 1) << i; this.bit++; } return v >>> 0; }
  used() { return (this.bit + 7) >> 3; }
}

/* ANS */
function ansInit(data, base, wide) {
  const size = data.length;
  if (size < 1) fail("ans empty");
  const x = data[size - 1] >> 6;
  if (x === 3 && !wide) fail("ans header");
  const n = x + 1;
  if (size < n) fail("ans short");
  let state = 0;
  for (let i = 1; i <= n; i++) state = state * 256 + data[size - i];
  state %= 2 ** (8 * n - 2);
  state += base;
  if (state >= base * 256) fail("ans state");
  return { data, offset: size - n, state };
}

function bitDecoder(r) {
  const zero = r.u8();
  const size = r.varint();
  const ans = ansInit(r.take(size), 4096, false);
  return () => {
    const p = 256 - zero;
    if (ans.state < 4096 && ans.offset > 0) ans.state = ans.state * 256 + ans.data[--ans.offset];
    const x = ans.state, quot = Math.floor(x / 256), rem = x % 256, xn = quot * p, val = rem < p;
    ans.state = val ? xn + rem : x - xn - p;
    return val;
  };
}

function symbolDecoder(r, bitLength) {
  const precisionBits = Math.min(20, Math.max(12, Math.floor((3 * bitLength) / 2)));
  const precision = 2 ** precisionBits;
  const count = r.varint();
  if (count > (r.bytes.length - r.at) * 64) fail("symbols");
  charge(count, 8);
  const prob = new Array(count).fill(0);
  for (let i = 0; i < count; i++) {
    const data = r.u8(), token = data & 3;
    if (token === 3) {
      const offset = data >> 2;
      if (i + offset >= count) fail("zero run");
      i += offset;
    } else {
      let p = data >> 2;
      for (let b = 0; b < token; b++) p += r.u8() * 2 ** (8 * (b + 1) - 2);
      prob[i] = p;
    }
  }
  charge(precision, 4);
  const lut = new Uint32Array(precision), cum = new Array(count);
  let total = 0;
  for (let i = 0; i < count; i++) {
    cum[i] = total;
    if (total + prob[i] > precision) fail("probability");
    lut.fill(i, total, total + prob[i]);
    total += prob[i];
  }
  if (count > 0 && total !== precision) fail("probability sum");
  const base = precision * 4;
  return {
    count,
    bytes: 8 * count + 4 * precision,
    start(r2) {
      const size = r2.varint();
      const ans = ansInit(r2.take(size), base, true);
      return () => {
        while (ans.state < base && ans.offset > 0) ans.state = ans.state * 256 + ans.data[--ans.offset];
        const quo = Math.floor(ans.state / precision), rem = ans.state % precision, sym = lut[rem];
        ans.state = quo * prob[sym] + rem - cum[sym];
        return sym;
      };
    },
  };
}

function decodeSymbols(r, count, components) {
  charge(count, 4);
  const out = new Array(count).fill(0);
  if (count === 0) return out;
  const scheme = r.u8();
  if (scheme === 0) {
    const tags = symbolDecoder(r, 5);
    if (tags.count === 0) fail("no tags");
    const next = tags.start(r);
    const bits = new Bits(r.bytes.subarray(r.at));
    for (let i = 0; i < count; i += components) {
      const length = next();
      if (length > 32) fail("tag");
      for (let j = 0; j < components; j++) out[i + j] = bits.read(length);
    }
    r.take(bits.used());
    release(tags.bytes);
  } else if (scheme === 1) {
    const length = r.u8();
    if (length < 1 || length > 18) fail("bit length");
    const symbols = symbolDecoder(r, length);
    if (symbols.count === 0) fail("no symbols");
    const next = symbols.start(r);
    for (let i = 0; i < count; i++) out[i] = next();
    release(symbols.bytes);
  } else fail("scheme");
  return out;
}

/* metadata */
function skipElement(r, depth) {
  if (depth > 16) fail("metadata depth");
  const entries = r.varint();
  for (let i = 0; i < entries; i++) { r.take(r.u8()); r.take(r.varint()); }
  const subs = r.varint();
  for (let i = 0; i < subs; i++) { r.take(r.u8()); skipElement(r, depth + 1); }
}

/* corner tables */
const next = (c) => (c === NONE ? NONE : c % 3 === 2 ? c - 2 : c + 1);
const prev = (c) => (c === NONE ? NONE : c % 3 === 0 ? c + 2 : c - 1);

class Table {
  constructor(faces) { this.opp = new Array(faces * 3).fill(NONE); this.vert = new Array(faces * 3).fill(NONE); this.left = []; }
  opposite(c) { return c === NONE ? NONE : this.opp[c]; }
  vertex(c) { return c === NONE ? NONE : this.vert[c]; }
  swingLeft(c) { return next(this.opposite(next(c))); }
  swingRight(c) { return prev(this.opposite(prev(c))); }
  rightCorner(c) { return this.opposite(next(c)); }
  leftCorner(c) { return this.opposite(prev(c)); }
  leftMost(v) { return this.left[v]; }
  onBoundary(v) { const c = this.left[v]; return c === NONE || this.swingLeft(c) === NONE; }
  setOpposite(a, b) { this.opp[a] = b; this.opp[b] = a; }
  ring(start, visit) {
    let c = start, leftward = true, guard = 0;
    while (c !== NONE) {
      if (++guard > this.opp.length) fail("ring");
      visit(c);
      if (leftward) {
        c = this.swingLeft(c);
        if (c === NONE) { c = this.swingRight(start); leftward = false; } else if (c === start) c = NONE;
      } else c = this.swingRight(c);
    }
  }
}

class SeamTable extends Table {
  constructor(base, seams) {
    super(0);
    charge(base.left.length, 1);
    charge(base.opp.length, 8);
    this.base = base;
    this.edge = new Array(base.opp.length).fill(false);
    this.onSeam = new Array(base.left.length).fill(false);
    this.opp = base.opp;
    for (const c of seams) this.addSeam(c);
    this.vert = new Array(base.opp.length).fill(NONE);
    this.recompute();
    release(4 * (base.opp.length - this.left.length));
    this.bytes = 5 * base.opp.length + base.left.length + 4 * this.left.length;
  }
  addSeam(c) {
    const mark = (k) => { put(this.edge, k, true); put(this.onSeam, this.base.vertex(next(k)), true); put(this.onSeam, this.base.vertex(prev(k)), true); };
    mark(c);
    const o = this.base.opposite(c);
    if (o !== NONE) mark(o);
  }
  opposite(c) { return c === NONE || this.edge[c] ? NONE : this.base.opposite(c); }
  recompute() {
    let count = 0, steps = 0;
    for (let v = 0; v < this.base.left.length; v++) {
      const c = this.base.left[v];
      if (c === NONE) continue;
      let id = count++, first = c;
      if (this.onSeam[v]) {
        let act = this.swingLeft(first);
        while (act !== NONE) { first = act; act = this.swingLeft(act); if (++steps > this.edge.length * 2 || act === c) fail("seam loop"); }
      }
      put(this.vert, first, id);
      this.left.push(first);
      let act = this.base.swingRight(first);
      while (act !== NONE && act !== first) {
        if (++steps > this.edge.length * 4) fail("seam ring");
        if (this.edge[next(act)] && this.left.length >= this.edge.length) fail("seam vertices");
        if (this.edge[next(act)]) { id = count++; this.left.push(act); }
        this.vert[act] = id;
        act = this.base.swingRight(act);
      }
    }
  }
}

/* edgebreaker */
const C = 0, S = 1, L = 3, R = 5, E = 7;
const VALENCE_SYMBOLS = [C, S, L, R, E];

function edgebreaker(r, limits) {
  const traversalType = r.u8();
  if (traversalType !== 0 && traversalType !== 2) fail("traversal " + traversalType);
  const newVertices = r.varint(), faces = r.varint();
  if (faces > limits.faces) fail("too many faces");
  if (newVertices > faces * 3) fail("vertices");
  const attributeData = r.u8();
  const symbols = r.varint(), splitSymbols = r.varint();
  if (symbols > faces || splitSymbols > symbols) fail("symbol counts");
  const splits = [];
  const splitCount = r.varint();
  if (splitCount > faces) fail("splits");
  const splitBytes = charge(splitCount, 12);
  let last = 0;
  for (let i = 0; i < splitCount; i++) {
    const step = r.varint();
    if (step > faces) fail("split source");
    const source = step + last;
    const delta = r.varint();
    if (delta > source) fail("split delta");
    splits.push({ source, split: source - delta, edge: 0 });
    last = source;
  }
  if (splitCount > 0) {
    const bits = new Bits(r.bytes.subarray(r.at));
    for (const s of splits) s.edge = bits.read(1);
    r.take(bits.used());
  }
  const maxVertices = newVertices + splitSymbols;
  charge(faces * 3, 8);
  charge(maxVertices, 4);
  let scratch = charge(maxVertices, 1 + 4 + 8);
  scratch += charge(faces, 8);
  scratch += charge(splitSymbols, 32);
  let traversalBits, startFace, seamDecoders, contexts, counters, contextBytes = 0;
  if (traversalType === 0) {
    const size = r.varint();
    traversalBits = new Bits(r.take(size));
    startFace = bitDecoder(r);
    seamDecoders = Array.from({ length: attributeData }, () => bitDecoder(r));
  } else {
    startFace = bitDecoder(r);
    seamDecoders = Array.from({ length: attributeData }, () => bitDecoder(r));
    contexts = [];
    counters = [];
    let total = 0;
    for (let i = 0; i < 6; i++) {
      const n = r.varint();
      total += n;
      if (total > faces) fail("contexts");
      contexts.push(decodeSymbols(r, n, 1));
      contextBytes += 4 * n;
      counters.push(n);
    }
  }
  const table = new Table(faces);
  const hole = new Array(maxVertices).fill(true);
  const valence = new Array(maxVertices).fill(0);
  const addVertex = () => { if (table.left.length >= maxVertices) fail("vertex overflow"); table.left.push(NONE); return table.left.length - 1; };
  const map = (c, v) => { if (v === NONE || v === undefined) fail("vertex"); put(table.vert, c, v); };
  const stack = [], splitCorners = new Map(), invalid = [];
  let faceCount = 0, context = -1, steps = 0;
  for (let symbolId = 0; symbolId < symbols; symbolId++) {
    const corner = 3 * faceCount++;
    let symbol;
    if (traversalType === 0) {
      symbol = traversalBits.read(1);
      if (symbol !== C) symbol |= traversalBits.read(2) << 1;
    } else if (context !== -1) {
      if (--counters[context] < 0) fail("context empty");
      symbol = VALENCE_SYMBOLS[contexts[context][counters[context]]];
      if (symbol === undefined) fail("context symbol");
    } else symbol = E;
    let checkSplit = false;
    if (symbol === C) {
      if (!stack.length) fail("C");
      const a = stack.at(-1);
      const x = table.vertex(next(a));
      const b = next(table.leftMost(x));
      if (b === NONE || a === b || table.opposite(a) !== NONE || table.opposite(b) !== NONE) fail("C edges");
      table.setOpposite(a, corner + 1);
      table.setOpposite(b, corner + 2);
      const aPrev = table.vertex(prev(a)), bNext = table.vertex(next(b));
      if (x === aPrev || x === bNext) fail("C degenerate");
      map(corner, x); map(corner + 1, bNext); map(corner + 2, aPrev);
      put(table.left, aPrev, corner + 2);
      put(hole, x, false);
      stack[stack.length - 1] = corner;
    } else if (symbol === R || symbol === L) {
      if (!stack.length) fail("RL");
      const a = stack.at(-1);
      if (table.opposite(a) !== NONE) fail("RL edge");
      const oppCorner = symbol === R ? corner + 2 : corner + 1;
      const cornerL = symbol === R ? corner + 1 : corner;
      const cornerR = symbol === R ? corner : corner + 2;
      table.setOpposite(oppCorner, a);
      const fresh = addVertex();
      map(oppCorner, fresh);
      table.left[fresh] = oppCorner;
      const vr = table.vertex(prev(a));
      map(cornerR, vr);
      put(table.left, vr, cornerR);
      map(cornerL, table.vertex(next(a)));
      stack[stack.length - 1] = corner;
      checkSplit = true;
    } else if (symbol === S) {
      if (!stack.length) fail("S");
      const b = stack.pop();
      if (splitCorners.has(symbolId)) stack.push(splitCorners.get(symbolId));
      if (!stack.length) fail("S stack");
      const a = stack.at(-1);
      if (a === b || table.opposite(a) !== NONE || table.opposite(b) !== NONE) fail("S edges");
      table.setOpposite(a, corner + 2);
      table.setOpposite(b, corner + 1);
      const p = table.vertex(prev(a));
      map(corner, p);
      map(corner + 1, table.vertex(next(a)));
      const bPrev = table.vertex(prev(b));
      map(corner + 2, bPrev);
      put(table.left, bPrev, corner + 2);
      let n = next(b);
      const vn = table.vertex(n);
      if (traversalType === 2) put(valence, p, get(valence, p) + get(valence, vn));
      put(table.left, p, vn === NONE ? NONE : table.leftMost(vn));
      const first = n;
      let turned = 0;
      while (n !== NONE) {
        if (++turned > faces * 3 || ++steps > faces * 3 * 64) fail("merge loop");
        map(n, p);
        n = table.swingLeft(n);
        if (n === first) fail("merge cycle");
      }
      put(table.left, vn, NONE);
      if (attributeData === 0) invalid.push(vn);
      stack[stack.length - 1] = corner;
    } else if (symbol === E) {
      for (let k = 0; k < 3; k++) { const v = addVertex(); map(corner + k, v); table.left[v] = corner + k; }
      stack.push(corner);
      checkSplit = true;
    } else fail("symbol");
    if (traversalType === 2) {
      const c = stack.at(-1), n = next(c), p = prev(c);
      const add = (k, amount) => { const v = table.vertex(k); put(valence, v, get(valence, v) + amount); };
      if (symbol === C || symbol === S) { add(n, 1); add(p, 1); }
      else if (symbol === R) { add(c, 1); add(n, 1); add(p, 2); }
      else if (symbol === L) { add(c, 1); add(n, 2); add(p, 1); }
      else { add(c, 2); add(n, 2); add(p, 2); }
      context = Math.min(7, Math.max(2, valence[table.vertex(n)])) - 2;
    }
    if (checkSplit) {
      const encoderId = symbols - symbolId - 1;
      while (splits.length) {
        const top = splits.at(-1);
        if (top.source > encoderId) fail("split order");
        if (top.source !== encoderId) break;
        splits.pop();
        const act = stack.at(-1);
        splitCorners.set(symbols - top.split - 1, top.edge === 1 ? next(act) : prev(act));
      }
    }
  }
  release(splitBytes + contextBytes);
  while (stack.length) {
    const c = stack.pop();
    if (!startFace()) continue;
    if (faceCount >= faces) fail("too many start faces");
    const vn = table.vertex(next(c));
    const b = next(table.leftMost(vn));
    const vx = table.vertex(next(b));
    const cc = next(table.leftMost(vx));
    if (b === NONE || cc === NONE || c === b || c === cc || b === cc) fail("start face");
    if (table.opposite(c) !== NONE || table.opposite(b) !== NONE || table.opposite(cc) !== NONE) fail("start edges");
    const vp = table.vertex(next(cc));
    const corner = 3 * faceCount++;
    table.setOpposite(corner, c);
    table.setOpposite(corner + 1, b);
    table.setOpposite(corner + 2, cc);
    map(corner, vx); map(corner + 1, vp); map(corner + 2, vn);
    for (let k = 0; k < 3; k++) put(hole, table.vertex(corner + k), false);
  }
  if (faceCount !== faces) fail("face count");
  let vertices = table.left.length;
  for (const bad of invalid) {
    let src = vertices - 1;
    while (src >= 0 && table.left[src] === NONE) src = --vertices - 1;
    if (src < bad) continue;
    const ids = [];
    table.ring(table.left[src], (c) => ids.push(c));
    for (const c of ids) { if (table.vertex(c) !== src) fail("remap"); map(c, bad); }
    put(table.left, bad, table.left[src]);
    table.left[src] = NONE;
    hole[bad] = hole[src];
    hole[src] = false;
    vertices--;
  }
  table.left.length = vertices;
  const seams = Array.from({ length: attributeData }, () => []);
  charge(faces * 3 * attributeData, 1);
  if (attributeData > 0) {
    for (let c = 0; c < faces * 3; c += 3) {
      for (const k of [c, c + 1, c + 2]) {
        const o = table.opposite(k);
        if (o === NONE) { for (const s of seams) s.push(k); continue; }
        if (Math.floor(o / 3) < c / 3) continue;
        for (let i = 0; i < attributeData; i++) if (seamDecoders[i]()) seams[i].push(k);
      }
    }
  }
  const inside = (k) => table.opposite(k) !== NONE;
  const seamTables = seams.map((s) => {
    if (s.some(inside)) return new SeamTable(table, s);
    release(faces * 3);
    return null;
  });
  const mesh = { table, faces, hole, seamTables };
  const assigned = assignPoints(mesh);
  release(scratch);
  return { ...mesh, ...assigned };
}

function assignPoints(mesh) {
  const { table, faces, hole, seamTables } = mesh;
  charge(faces * 3, 4);
  if (!seamTables.length && table.vert.some((v) => !(v >= 0 && v < table.left.length))) fail("vertex");
  if (!seamTables.length) return { indices: table.vert.slice(), points: table.left.length };
  const corners = new Array(faces * 3).fill(NONE);
  let points = 0, steps = 0;
  const cuts = seamTables.filter(Boolean);
  for (let v = 0; v < table.left.length; v++) {
    let c = table.left[v];
    if (c === NONE) continue;
    let first = c;
    if (!hole[v]) {
      for (const seam of cuts) {
        if (!seam.onSeam[v]) continue;
        const id = seam.vertex(c);
        let act = table.swingRight(c), found = false;
        while (act !== c) {
          if (++steps > faces * 3 * 32 || act === NONE) fail("seam search");
          if (seam.vertex(act) !== id) { first = act; found = true; break; }
          act = table.swingRight(act);
        }
        if (found) break;
      }
    }
    c = first;
    corners[c] = points++;
    let before = c;
    c = table.swingRight(c);
    while (c !== NONE && c !== first) {
      if (++steps > faces * 3 * 40) fail("point ring");
      corners[c] = cuts.some((s) => s.vertex(c) !== s.vertex(before)) ? points++ : corners[before];
      before = c;
      c = table.swingRight(c);
    }
  }
  if (corners.includes(NONE)) fail("unassigned corner");
  return { indices: corners, points };
}

/* traversal */
function traverse(table, faces, indices, method) {
  const vertices = table.left.length;
  const faceSeen = new Array(faces).fill(false);
  const vertexMap = new Array(vertices).fill(NONE);
  const entryCorner = [], points = [];
  const seenVertex = (v) => v >= 0 && v < vertices && vertexMap[v] !== NONE;
  const visit = (v, c) => { put(vertexMap, v, entryCorner.length); entryCorner.push(c); points.push(indices[c]); };
  const seenFace = (c) => c === NONE || faceSeen[Math.floor(c / 3)];
  if (method === 0) {
    for (let start = 0; start < faces * 3; start += 3) {
      if (seenFace(start)) continue;
      const stack = [start];
      const nv = table.vertex(next(start)), pv = table.vertex(prev(start));
      if (!seenVertex(nv)) visit(nv, next(start));
      if (!seenVertex(pv)) visit(pv, prev(start));
      while (stack.length) {
        let c = stack.at(-1);
        if (seenFace(c)) { stack.pop(); continue; }
        for (;;) {
          faceSeen[Math.floor(c / 3)] = true;
          const v = table.vertex(c);
          if (!seenVertex(v)) {
            const boundary = table.onBoundary(v);
            visit(v, c);
            if (!boundary) { c = table.rightCorner(c); if (c === NONE) fail("interior"); continue; }
          }
          const right = table.rightCorner(c), left = table.leftCorner(c);
          if (seenFace(right)) {
            if (seenFace(left)) { stack.pop(); break; }
            c = left;
          } else if (seenFace(left)) c = right;
          else { stack[stack.length - 1] = left; stack.push(right); break; }
        }
      }
    }
  } else {
    const degree = new Array(vertices).fill(0);
    const stacks = [[], [], []];
    let best = 0;
    const priority = (c) => { const v = table.vertex(c); if (seenVertex(v)) return 0; put(degree, v, get(degree, v) + 1); return degree[v] > 1 ? 1 : 2; };
    const push = (c, p) => { stacks[p].push(c); if (p < best) best = p; };
    const pop = () => { for (let i = best; i < 3; i++) if (stacks[i].length) { best = i; return stacks[i].pop(); } return NONE; };
    for (let start = 0; start < faces * 3; start += 3) {
      stacks[0].push(start);
      best = 0;
      for (const k of [next(start), prev(start), start]) if (!seenVertex(table.vertex(k))) visit(table.vertex(k), k);
      let c;
      while ((c = pop()) !== NONE) {
        if (seenFace(c)) continue;
        for (;;) {
          faceSeen[Math.floor(c / 3)] = true;
          const v = table.vertex(c);
          if (!seenVertex(v)) visit(v, c);
          const right = table.rightCorner(c), left = table.leftCorner(c);
          const rightSeen = seenFace(right), leftSeen = seenFace(left);
          if (!leftSeen) {
            const p = priority(left);
            if (rightSeen && p <= best) { c = left; continue; }
            push(left, p);
          }
          if (!rightSeen) {
            const p = priority(right);
            if (p <= best) { c = right; continue; }
            push(right, p);
          }
          break;
        }
      }
    }
  }
  return { vertexMap, entryCorner, points };
}

/* prediction */
const toInt = (v) => v | 0;

function wrapTransform(r) {
  const min = r.i32(), max = r.i32();
  const dif = max - min;
  if (dif < 0 || dif >= 2147483647) fail("wrap bounds");
  const span = dif + 1;
  return (pred, corr, out, at) => {
    for (let c = 0; c < pred.length; c++) {
      let v = toInt(Math.min(max, Math.max(min, pred[c])) + corr[at + c]);
      if (v > max) v = toInt(v - span);
      else if (v < min) v = toInt(v + span);
      out[at + c] = v;
    }
  };
}

function octahedron(q) {
  const maxQ = 2 ** q - 1, maxValue = maxQ - 1, center = maxValue / 2;
  const canonical = (s, t) => {
    if ((s === 0 && t === 0) || (s === 0 && t === maxValue) || (s === maxValue && t === 0)) return [maxValue, maxValue];
    if (s === 0 && t > center) return [s, center - (t - center)];
    if (s === maxValue && t < center) return [s, center + (center - t)];
    if (t === maxValue && s < center) return [center + (center - s), t];
    if (t === 0 && s > center) return [center - (s - center), t];
    return [s, t];
  };
  return { maxQ, maxValue, center, canonical };
}

function octahedronTransform(r) {
  const maxQ = r.i32();
  r.i32();
  if (maxQ < 3 || maxQ % 2 === 0) fail("octahedron bounds");
  const q = 32 - Math.clz32(maxQ);
  if (q < 2 || q > 30) fail("octahedron bits");
  const box = octahedron(q), center = box.center, mod = 2 ** q - 1;
  const invert = (p) => {
    let [s, t] = p, ss, st;
    if (s >= 0 && t >= 0) { ss = 1; st = 1; } else if (s <= 0 && t <= 0) { ss = -1; st = -1; } else { ss = s > 0 ? 1 : -1; st = t > 0 ? 1 : -1; }
    const cs = ss * center, ct = st * center;
    let us = toInt(s + s - cs), ut = toInt(t + t - ct);
    if (ss * st >= 0) { const temp = us; us = toInt(-ut); ut = toInt(-temp); } else { const temp = us; us = ut; ut = temp; }
    us = toInt(us + cs); ut = toInt(ut + ct);
    return [Math.trunc(us / 2), Math.trunc(ut / 2)];
  };
  const rotate = ([a, b], n) => (n === 1 ? [b, -a] : n === 2 ? [-a, -b] : n === 3 ? [-b, a] : [a, b]);
  const rotation = ([x, y]) => (x === 0 ? (y === 0 ? 0 : y > 0 ? 3 : 1) : x > 0 ? (y >= 0 ? 2 : 1) : y <= 0 ? 0 : 3);
  const modMax = (x) => (x > center ? x - mod : x < -center ? x + mod : x);
  return (pred, corr, out, at) => {
    let p = [toInt(pred[0] - center), toInt(pred[1] - center)];
    const diamond = Math.abs(p[0]) + Math.abs(p[1]) <= center;
    if (!diamond) p = invert(p);
    const bottomLeft = (p[0] === 0 && p[1] === 0) || (p[0] < 0 && p[1] <= 0);
    const turns = rotation(p);
    if (!bottomLeft) p = rotate(p, turns);
    let o = [modMax(toInt(p[0] + corr[at])), modMax(toInt(p[1] + corr[at + 1]))];
    if (!bottomLeft) o = rotate(o, (4 - turns) % 4);
    if (!diamond) o = invert(o);
    out[at] = toInt(o[0] + center);
    out[at + 1] = toInt(o[1] + center);
  };
}

function isqrt(n) {
  if (n === 0n) return 0n;
  let act = n, root = 1n;
  while (act >= 2n) { root *= 2n; act /= 4n; }
  do { root = (root + n / root) / 2n; } while (root * root > n);
  return root;
}
const i64 = (v) => BigInt.asIntN(64, v);
const abs = (v) => (v < 0n ? -v : v);

function predict(r, method, transformType, corr, components, ctx) {
  const { table, order, parent } = ctx;
  const count = order.entryCorner.length;
  const out = new Array(corr.length).fill(0);
  const zero = new Array(components).fill(0);
  const previous = (p) => out.slice((p - 1) * components, p * components);
  const transform = () => (transformType === 3 && components !== 2 ? fail("octahedron width") : transformType === 1 ? wrapTransform(r) : transformType === 3 ? octahedronTransform(r) : fail("transform " + transformType));
  const parallelogram = (p, c) => {
    const o = table.opposite(c);
    if (o === NONE) return null;
    const a = order.vertexMap[table.vertex(o)], b = order.vertexMap[table.vertex(next(o))], d = order.vertexMap[table.vertex(prev(o))];
    if (!(a < p && b < p && d < p)) return null;
    return zero.map((_, k) => toInt(out[b * components + k] + out[d * components + k] - out[a * components + k]));
  };
  if (method === 0) {
    const t = transform();
    t(zero, corr, out, 0);
    for (let p = 1; p < count; p++) t(previous(p), corr, out, p * components);
  } else if (method === 1) {
    const t = transform();
    t(zero, corr, out, 0);
    for (let p = 1; p < count; p++) t(parallelogram(p, order.entryCorner[p]) ?? previous(p), corr, out, p * components);
  } else if (method === 4) {
    const crease = [];
    for (let i = 0; i < 4; i++) {
      const n = r.varint();
      if (n > table.opp.length) fail("flags");
      const flags = [];
      charge(n, 1);
      if (n > 0) { const bit = bitDecoder(r); for (let j = 0; j < n; j++) flags.push(bit()); }
      crease.push(flags);
    }
    const t = transform();
    const used = [0, 0, 0, 0];
    let total = 0;
    t(zero, corr, out, 0);
    for (let p = 1; p < count; p++) {
      const start = order.entryCorner[p];
      let c = start, first = true, steps = 0;
      const found = [];
      while (c !== NONE) {
        if (++steps > table.opp.length || ++total > table.opp.length * 64) fail("fan");
        const value = parallelogram(p, c);
        if (value) { found.push(value); if (found.length === 4) break; }
        c = first ? table.swingLeft(c) : table.swingRight(c);
        if (c === start) break;
        if (c === NONE && first) { first = false; c = table.swingRight(start); }
      }
      let n = 0;
      const sum = zero.slice();
      for (const value of found) {
        const ctxId = found.length - 1;
        const pos = used[ctxId]++;
        if (pos >= crease[ctxId].length) fail("crease");
        if (!crease[ctxId][pos]) { n++; for (let k = 0; k < components; k++) sum[k] = toInt(sum[k] + value[k]); }
      }
      t(n === 0 ? previous(p) : sum.map((v) => Math.trunc(v / n)), corr, out, p * components);
    }
    release(crease.reduce((bytes, flags) => bytes + flags.length, 0));
  } else if (method === 5) {
    if (components !== 2) fail("uv components");
    const n = r.i32();
    if (n < 0 || n > table.opp.length) fail("orientations");
    charge(n, 1);
    const orientations = [];
    if (n > 0 || true) {
      const bit = bitDecoder(r);
      let last = true;
      for (let i = 0; i < n; i++) { if (!bit()) last = !last; orientations.push(last); }
    }
    const t = transform();
    const uv = (e) => [BigInt(out[e * 2]), BigInt(out[e * 2 + 1])];
    const position = (e) => parent(get(order.points, e)).map(BigInt);
    for (let p = 0; p < count; p++) {
      const c = order.entryCorner[p];
      const ni = order.vertexMap[table.vertex(next(c))], pi = order.vertexMap[table.vertex(prev(c))];
      if (ni < 0 || pi < 0) fail("uv neighbours");
      let pred = null;
      if (pi < p && ni < p) {
        const nuv = uv(ni), puv = uv(pi);
        if (nuv[0] === puv[0] && nuv[1] === puv[1]) pred = puv;
        else {
          const tip = position(p), np = position(ni), pp = position(pi);
          const pn = pp.map((v, k) => v - np[k]);
          const norm2 = pn.reduce((s, v) => s + v * v, 0n);
          if (norm2 !== 0n) {
            const cn = tip.map((v, k) => v - np[k]);
            const dot = pn.reduce((s, v, k) => s + v * cn[k], 0n);
            const puvd = [puv[0] - nuv[0], puv[1] - nuv[1]];
            const x = [i64(nuv[0] * norm2 + dot * puvd[0]), i64(nuv[1] * norm2 + dot * puvd[1])];
            const xpos = np.map((v, k) => v + (dot * pn[k]) / norm2);
            const cx2 = tip.reduce((s, v, k) => s + (v - xpos[k]) ** 2n, 0n);
            const scale = isqrt(BigInt.asUintN(64, cx2 * norm2));
            const cx = [i64(puvd[1] * scale), i64(-puvd[0] * scale)];
            if (!orientations.length) fail("orientation underflow");
            const sign = orientations.pop() ? 1n : -1n;
            pred = [i64(x[0] + sign * cx[0]) / norm2, i64(x[1] + sign * cx[1]) / norm2];
          }
        }
      }
      if (!pred) {
        let e = pi < p ? pi : -1;
        if (ni < p) e = ni;
        else if (p > 0) e = p - 1;
        pred = p === 0 && ni >= p ? [0n, 0n] : uv(e);
      }
      t([Number(BigInt.asIntN(32, pred[0])), Number(BigInt.asIntN(32, pred[1]))], corr, out, p * 2);
    }
    release(n);
  } else if (method === 6) {
    if (components !== 2 || transformType !== 3) fail("normal components");
    const maxQ = r.i32();
    r.at -= 4;
    const t = transform();
    const box = octahedron(32 - Math.clz32(maxQ));
    const flip = bitDecoder(r);
    const position = (c) => { const e = order.vertexMap[table.vertex(c)]; if (e < 0) fail("normal entry"); return parent(get(order.points, e)).map(BigInt); };
    for (let p = 0; p < count; p++) {
      const c = order.entryCorner[p];
      const centre = position(c);
      const sum = [0n, 0n, 0n];
      table.ring(c, (k) => {
        const a = position(next(k)).map((v, i) => v - centre[i]), b = position(prev(k)).map((v, i) => v - centre[i]);
        sum[0] = i64(sum[0] + a[1] * b[2] - a[2] * b[1]);
        sum[1] = i64(sum[1] + a[2] * b[0] - a[0] * b[2]);
        sum[2] = i64(sum[2] + a[0] * b[1] - a[1] * b[0]);
      });
      const total = abs(sum[0]) + abs(sum[1]) + abs(sum[2]);
      const bound = 1n << 29n;
      let v = total > bound ? sum.map((x) => x / (total / bound)) : sum;
      let vec = v.map((x) => Number(BigInt.asIntN(32, x)));
      const length = Math.abs(vec[0]) + Math.abs(vec[1]) + Math.abs(vec[2]);
      const centerValue = box.center;
      if (length === 0) vec = [centerValue, 0, 0];
      else {
        const a = Number((BigInt(vec[0]) * BigInt(centerValue)) / BigInt(length)), b = Number((BigInt(vec[1]) * BigInt(centerValue)) / BigInt(length));
        const rest = centerValue - Math.abs(a) - Math.abs(b);
        vec = [a, b, vec[2] >= 0 ? rest : -rest];
      }
      if (flip()) vec = vec.map((x) => -x);
      let s, tt;
      if (vec[0] >= 0) { s = vec[1] + centerValue; tt = vec[2] + centerValue; }
      else {
        s = vec[1] < 0 ? Math.abs(vec[2]) : box.maxValue - Math.abs(vec[2]);
        tt = vec[2] < 0 ? Math.abs(vec[1]) : box.maxValue - Math.abs(vec[1]);
      }
      t(box.canonical(s, tt), corr, out, p * 2);
    }
  } else fail("method " + method);
  return out;
}

/* attributes */
const SIZES = [0, 1, 1, 2, 2, 4, 4, 8, 8, 4, 8, 1];

export function decode(bytes, limits = {}, wanted) {
  limits = { faces: 1 << 22, points: 1 << 22, bytes: 1 << 29, ...limits };
  limit = limits.bytes;
  held = 0;
  peak = 0;
  const r = new Reader(bytes);
  if (String.fromCharCode(...r.take(5)) !== "DRACO") fail("magic");
  const major = r.u8(), minor = r.u8(), type = r.u8(), method = r.u8(), flags = r.u16();
  if (major !== 2 || minor !== 2) fail(`version ${major}.${minor}`);
  if (type !== 1) fail("point cloud");
  if (flags & 0x8000) {
    const n = r.varint();
    for (let i = 0; i < n; i++) { r.varint(); skipElement(r, 0); }
    skipElement(r, 0);
  }
  let indices, points, mesh, faces;
  if (method === 0) {
    faces = r.varint();
    points = r.varint();
    if (faces > limits.faces || points > limits.points) fail("limits");
    charge(faces * 3, 4);
    const connectivity = r.u8();
    if (connectivity === 0) {
      const symbols = decodeSymbols(r, faces * 3, 1);
      let last = 0;
      indices = symbols.map((s) => { const d = s >>> 1; last = toInt(last + (s & 1 ? -d : d)); if (last < 0 || last >= points) fail("index"); return last; });
      release(4 * faces * 3);
    } else if (connectivity === 1) {
      indices = [];
      for (let i = 0; i < faces * 3; i++) {
        const v = points < 256 ? r.u8() : points < 65536 ? r.u16() : points < 1 << 21 ? r.varint() : r.u32();
        if (v >= points) fail("index");
        indices.push(v);
      }
    } else fail("connectivity");
  } else if (method === 1) {
    mesh = edgebreaker(r, limits);
    faces = mesh.faces;
    ({ indices, points } = mesh);
    if (points > limits.points) fail("limits");
  } else fail("method");

  const decoderCount = r.u8();
  const decoders = [];
  let positionDecoder = false;
  for (let i = 0; i < decoderCount; i++) {
    const d = { data: -1, kind: 0, traversal: 0 };
    if (method === 1) {
      d.data = r.i8();
      d.kind = r.u8();
      d.traversal = r.u8();
      if (d.kind > 1 || d.traversal > 1) fail("decoder kind");
      if (d.data < 0) { if (positionDecoder) fail("two positions"); positionDecoder = true; }
      else if (d.data >= mesh.seamTables.length || decoders.some((o) => o.data === d.data)) fail("attribute data");
      if (d.kind === 1 && (d.data < 0 || d.traversal !== 0)) fail("corner decoder");
    }
    decoders.push(d);
  }
  let total = 0;
  for (const d of decoders) {
    const n = r.varint();
    total += n;
    if (n === 0 || total > 64) fail("attribute count");
    d.attributes = [];
    for (let i = 0; i < n; i++) {
      const a = { type: r.u8(), data: r.u8(), components: r.u8(), normalized: r.u8() !== 0, id: r.varint() };
      if (a.id > 4294967295) fail("id");
      if (a.data < 1 || a.data > 11 || a.components < 1) fail("attribute");
      d.attributes.push(a);
    }
    for (const a of d.attributes) { a.decoder = r.u8(); if (a.decoder > 3) fail("decoder type"); }
  }
  const attributes = [];
  let position;
  for (const d of decoders) {
    let order, table, orderBytes = charge(points, 4);
    if (method === 1) {
      table = (d.kind === 1 && mesh.seamTables[d.data]) || mesh.table;
      orderBytes += charge(table.left.length, 12);
      let scratch = charge(faces, 1);
      if (d.traversal === 1) { scratch += charge(table.left.length, 4); scratch += charge(table.opp.length, 8); }
      order = traverse(table, faces, indices, d.traversal);
      const map = new Array(points).fill(NONE);
      for (let c = 0; c < faces * 3; c++) { const e = order.vertexMap[table.vertex(c)]; if (e === NONE) fail("unmapped"); map[indices[c]] = e; }
      if (map.includes(NONE)) fail("unmapped point");
      d.map = map;
      release(scratch);
    } else {
      orderBytes += charge(points, 4);
      order = { points: Array.from({ length: points }, (_, i) => i), entryCorner: new Array(points).fill(0) };
      d.map = order.points;
    }
    const entries = order.points.length;
    for (const a of d.attributes) {
      if (a.decoder === 0) {
        const size = SIZES[a.data] * a.components;
        a.raw = r.take(size * entries);
      } else {
        const components = a.decoder === 3 ? 2 : a.components;
        if (a.decoder === 3 && (a.components !== 3 || a.data !== 9)) fail("normals");
        const prediction = r.i8();
        let transform = -1;
        if (prediction !== -2) transform = r.i8();
        const count = entries * components;
        let values;
        if (r.u8() > 0) values = decodeSymbols(r, count, components);
        else { const width = r.u8(); if (width < 1 || width > 4) fail("width"); charge(count, 4); values = Array.from({ length: count }, () => r.le(width)); }
        if (count > 0 && transform !== 3) values = values.map((v) => (v % 2 === 0 ? v / 2 : -(v - 1) / 2 - 1) | 0);
        else values = values.map(toInt);
        if (prediction !== -2) {
          if (method !== 1 && prediction !== 0) fail("mesh prediction on sequential");
          if ((prediction === 5 || prediction === 6) && !position) fail("no parent");
          values = predict(r, prediction, transform, values, components, { table, order, parent: position });
        }
        a.ints = values;
        a.intComponents = components;
      }
      a.held = a.ints ? 4 * a.ints.length : 0;
      if (a.type === 0 && !position && a.components === 3 && (a.ints || a.data === 9)) {
        const map = d.map;
        a.held = 0;
        d.parent = true;
        position = (point) => {
          const e = get(map, point);
          if (a.ints) {
            if (e * 3 + 3 > a.ints.length) fail("position");
            return a.ints.slice(e * 3, e * 3 + 3);
          }
          if ((e * 3 + 3) * 4 > a.raw.length) fail("position");
          const view = new DataView(a.raw.buffer, a.raw.byteOffset, a.raw.byteLength);
          return [0, 1, 2].map((k) => {
            const value = view.getFloat32((e * 3 + k) * 4, true);
            if (!(value >= -2147483648 && value < 2147483648)) fail("position not finite");
            return Math.trunc(value);
          });
        };
      }
    }
    for (const a of d.attributes) {
      if (a.decoder === 2) {
        a.min = Array.from({ length: a.components }, () => r.f32());
        a.range = r.f32();
        a.bits = r.u8();
        if (a.bits < 1 || a.bits > 30 || a.data !== 9) fail("quantization");
      } else if (a.decoder === 3) {
        a.bits = r.u8();
        if (a.bits < 2 || a.bits > 30) fail("normal bits");
      }
    }
    for (const a of d.attributes) {
      if (!wanted || (wanted.includes(a.id) && !attributes.some((o) => o.id === a.id))) attributes.push(finish(a, d.map));
      release(a.held);
    }
    release(orderBytes - (d.parent ? 4 * points : 0));
    if (d.data >= 0 && mesh.seamTables[d.data]) { release(mesh.seamTables[d.data].bytes); mesh.seamTables[d.data] = null; }
  }
  if (wanted && wanted.some((id) => !attributes.some((o) => o.id === id))) fail("missing attribute");
  return { peak, indices, points, attributes, consumed: r.at, length: bytes.length };
}

function finish(a, map) {
  if (![1, 2, 3, 4, 5, 6, 9, 11].includes(a.data)) fail("64-bit attribute");
  if (a.data === 9 && a.decoder === 1) fail("float without restore");
  charge(map.length * a.components * SIZES[a.data], 1);
  const out = [];
  const f = Math.fround;
  const size = SIZES[a.data];
  for (const e of map) {
    const stored = a.decoder === 0 ? a.raw.length / (size * a.components) : a.ints.length / a.intComponents;
    if (!(e >= 0 && e < stored)) fail("entry");
    if (a.decoder === 0) {
      const view = new DataView(a.raw.buffer, a.raw.byteOffset + e * size * a.components, size * a.components);
      for (let k = 0; k < a.components; k++) out.push([null, () => view.getInt8(k), () => view.getUint8(k), () => view.getInt16(k * 2, true), () => view.getUint16(k * 2, true), () => view.getInt32(k * 4, true), () => view.getUint32(k * 4, true), null, null, () => view.getFloat32(k * 4, true), null, () => view.getUint8(k)][a.data]());
    } else if (a.decoder === 1) {
      const casts = [null, (v) => (v << 24) >> 24, (v) => v & 255, (v) => (v << 16) >> 16, (v) => v & 65535, (v) => v | 0, (v) => v >>> 0];
      for (let k = 0; k < a.components; k++) out.push(casts[a.data](a.ints[e * a.components + k]));
    } else if (a.decoder === 2) {
      const delta = f(a.range / f(2 ** a.bits - 1));
      for (let k = 0; k < a.components; k++) out.push(f(f(f(a.ints[e * a.components + k]) * delta) + a.min[k]));
    } else {
      const maxValue = 2 ** a.bits - 2;
      const scale = f(2 / f(maxValue));
      let y = f(f(a.ints[e * 2] * scale) - 1), z = f(f(a.ints[e * 2 + 1] * scale) - 1);
      const x = f(f(1 - Math.abs(y)) - Math.abs(z));
      const off = x < 0 ? -x : 0;
      y = f(y + (y < 0 ? off : -off));
      z = f(z + (z < 0 ? off : -off));
      const n = f(f(f(x * x) + f(y * y)) + f(z * z));
      if (n < 1e-6) out.push(0, 0, 0);
      else { const d = f(1 / f(Math.sqrt(n))); out.push(f(x * d), f(y * d), f(z * d)); }
    }
  }
  return { id: a.id, type: a.type, data: a.data, components: a.components, normalized: a.normalized, values: out };
}
