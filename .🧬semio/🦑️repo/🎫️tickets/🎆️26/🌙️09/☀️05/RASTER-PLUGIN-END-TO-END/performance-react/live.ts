/** ⏱️ Live preview cost of one appended point after 100, 1,000 and 10,000 points, brush size 200 on 1500 × 1500 pixels. */
const base = "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing";
const { LiveStroke } = await import(`${base}/🖌️live-stroke/🟦️.ts`);
const SIDE = 1500, SIZE = 200;
const point = (index: number): [number, number] => {
  const travelled = index * 8, lane = Math.floor(travelled / 1200) % 5, along = travelled % 1200;
  return [150 + (lane % 2 ? 1200 - along : along), 150 + lane * 160 + 20 * Math.sin(index / 9)];
};
const selection = new Uint8Array(SIDE * SIDE).fill(200);
const cases = [
  ["hard brush", { hardness: 1, ink: { kind: "color", color: [0, 0, 0] } }],
  ["soft brush", { hardness: 0, ink: { kind: "color", color: [0, 0, 0] } }],
  ["eraser", { hardness: 0.5, ink: { kind: "checker" } }],
  ["selected soft brush", { hardness: 0, ink: { kind: "color", color: [0, 0, 0] }, selection }],
] as const;
for (const [name, extra] of cases) {
  const row: string[] = [];
  for (const count of [100, 1000, 10000]) {
    const stroke = new LiveStroke({ width: SIDE, height: SIDE, size: SIZE, opacity: 1, ...extra }, new Uint8ClampedArray(SIDE * SIDE * 4));
    for (let index = 0; index < count; index++) stroke.extend(point(index));
    const times: number[] = [];
    let area = 0;
    stroke.extend([150, 1350]);
    for (let index = 1; index <= 101; index++) {
      stroke.takeChanged();
      const start = performance.now();
      stroke.extend([150 + index * 8, 1350]);
      times.push(performance.now() - start);
      const changed = stroke.takeChanged();
      area = Math.max(area, changed ? changed.width * changed.height : 0);
    }
    times.sort((a, b) => a - b);
    row.push(`${count}: ${(times.reduce((sum, time) => sum + time, 0) / times.length).toFixed(2)} ms (max ${times[times.length - 1]!.toFixed(1)}, dirty ≤ ${area} px)`);
  }
  console.log(`${name} | ${row.join(" | ")}`);
}
const start = performance.now();
for (let index = 0; index < 5; index++) new LiveStroke({ width: SIDE, height: SIDE, size: SIZE, opacity: 1, hardness: 1, ink: { kind: "checker" } }, new Uint8ClampedArray(SIDE * SIDE * 4));
console.log(`buffers for one stroke: ${((performance.now() - start) / 5).toFixed(2)} ms, ${SIDE * SIDE * 5} bytes`);
