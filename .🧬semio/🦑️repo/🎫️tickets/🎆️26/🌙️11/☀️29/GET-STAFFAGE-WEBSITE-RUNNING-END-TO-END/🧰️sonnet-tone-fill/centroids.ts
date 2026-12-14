/** [DEBUG] Where the dots of the aligned MuPDF rasters sit: for every 6 px period of a strip inside the shape (lattice pitch 6 px, origin at the page corner) the centroid of the ink against the lattice position, for the pattern and for the explicit dots. */
import sharp from "sharp";
const d = process.env.DUMP!;
const pitch = 6;
for (const name of ["a-screen", "a-dots"]) {
  const { data, info } = await sharp(`${d}/${name}.png`).greyscale().raw().toBuffer({ resolveWithObject: true });
  const { width } = info;
  const ink = (x: number, y: number) => 1 - data[y * width + x]! / 255;
  const devs = { x: [] as number[], y: [] as number[] };
  const strips = [[60, 200, 40, 140], [60, 200, 460, 640]] as const;
  for (const [xa, xb, ya, yb] of strips) {
    for (let k = Math.ceil(xa / pitch); k * pitch + pitch / 2 < xb; k++) {
      let m = 0, mx = 0;
      for (let x = k * pitch - pitch / 2; x < k * pitch + pitch / 2; x++) for (let y = ya; y < yb; y++) { const v = ink(x, y); m += v; mx += v * (x + 0.5); }
      devs.x.push(mx / m - k * pitch);
    }
    for (let k = Math.ceil(ya / pitch); k * pitch + pitch / 2 < yb; k++) {
      let m = 0, my = 0;
      for (let y = k * pitch - pitch / 2; y < k * pitch + pitch / 2; y++) for (let x = xa; x < xb; x++) { const v = ink(x, y); m += v; my += v * (y + 0.5); }
      devs.y.push(my / m - k * pitch);
    }
  }
  const stat = (v: number[]) => { const a = v.map(Math.abs).sort((p, q) => p - q); return `median ${a[Math.floor(a.length / 2)]!.toFixed(3)} max ${a.at(-1)!.toFixed(3)} (n ${a.length})`; };
  console.log(name, "x", stat(devs.x), "y", stat(devs.y));
}
