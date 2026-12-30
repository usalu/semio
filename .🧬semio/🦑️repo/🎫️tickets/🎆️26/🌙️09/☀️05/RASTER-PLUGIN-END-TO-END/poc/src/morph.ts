/** 🫧️ Grow, shrink and feather of a selection mask with an exact Euclidean distance transform and box blurs. */
export type Morph = "grow" | "shrink" | "feather";

function transform1(f: Float64Array, n: number, d: Float64Array, v: Int32Array, z: Float64Array): void {
  let k = 0;
  v[0] = 0;
  z[0] = -Infinity;
  z[1] = Infinity;
  for (let q = 1; q < n; q++) {
    let s = (f[q]! + q * q - (f[v[k]!]! + v[k]! * v[k]!)) / (2 * q - 2 * v[k]!);
    while (s <= z[k]!) {
      k--;
      s = (f[q]! + q * q - (f[v[k]!]! + v[k]! * v[k]!)) / (2 * q - 2 * v[k]!);
    }
    v[++k] = q;
    z[k] = s;
    z[k + 1] = Infinity;
  }
  k = 0;
  for (let q = 0; q < n; q++) {
    while (z[k + 1]! < q) k++;
    d[q] = (q - v[k]!) * (q - v[k]!) + f[v[k]!]!;
  }
}

function squaredDistance(mask: Uint8Array, width: number, height: number, selected: boolean): Float32Array {
  const far = 1e12, out = new Float32Array(width * height);
  const side = Math.max(width, height), f = new Float64Array(side), d = new Float64Array(side), v = new Int32Array(side), z = new Float64Array(side + 1);
  for (let x = 0; x < width; x++) {
    for (let y = 0; y < height; y++) f[y] = mask[y * width + x]! >= 128 === selected ? 0 : far;
    transform1(f, height, d, v, z);
    for (let y = 0; y < height; y++) out[y * width + x] = d[y]!;
  }
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) f[x] = out[y * width + x]!;
    transform1(f, width, d, v, z);
    for (let x = 0; x < width; x++) out[y * width + x] = d[x]!;
  }
  return out;
}

function boxBlur(source: Uint8Array, target: Uint8Array, length: number, lines: number, step: number, stride: number, radius: number): void {
  const window = radius * 2 + 1;
  for (let line = 0; line < lines; line++) {
    const start = line * stride;
    let sum = 0;
    const at = (i: number) => source[start + Math.max(0, Math.min(length - 1, i)) * step]!;
    for (let i = -radius; i <= radius; i++) sum += at(i);
    for (let i = 0; i < length; i++) {
      target[start + i * step] = (sum + radius) / window;
      sum += at(i + radius + 1) - at(i - radius);
    }
  }
}

export function morphMask(mask: Uint8Array<ArrayBuffer>, width: number, height: number, kind: Morph, radius: number): Uint8Array<ArrayBuffer> {
  if (kind === "feather") {
    const out = mask.slice(), scratch = new Uint8Array(mask.length), r = Math.max(1, Math.round(radius / 2));
    for (let pass = 0; pass < 3; pass++) {
      boxBlur(out, scratch, width, height, 1, width, r);
      boxBlur(scratch, out, height, width, width, 1, r);
    }
    return out;
  }
  const distance = squaredDistance(mask, width, height, kind === "grow");
  const out = new Uint8Array(mask.length);
  for (let i = 0; i < out.length; i++) out[i] = (kind === "grow" ? distance[i]! <= radius * radius : distance[i]! > radius * radius) ? 255 : 0;
  return out;
}
