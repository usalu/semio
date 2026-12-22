const { Regions } = await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🗺️fill-regions/🟦️.ts");
let seed = 9;
const below = (limit: number) => (seed = (seed * 48271) % 2147483647) % limit;
function report(name: string, fill: (regions: InstanceType<typeof Regions>) => void) {
  const started = performance.now();
  const regions = new Regions(1600, 1200);
  fill(regions);
  const loaded = performance.now() - started;
  let steps = 0, longest = 0, step;
  do {
    const begun = performance.now();
    step = regions.step();
    longest = Math.max(longest, performance.now() - begun);
    steps++;
  } while (step.state === "pending");
  console.log(`${name}: ${step.regions.length} regions, load ${loaded.toFixed(0)} ms, total ${(performance.now() - started).toFixed(0)} ms, ${steps} steps, longest ${longest.toFixed(1)} ms`);
}
report("mesh", (regions) => {
  const at = (x: number, y: number): [number, number, number] => [x * 6.4 - 800 + ((x * 7 + y * 3) % 5) * 0.3, y * 6 - 600 + ((x * 3 + y * 11) % 7) * 0.2, 1];
  for (let y = 0; y < 200; y++) for (let x = 0; x < 250; x++) {
    const paint = 1 + ((Math.floor(x / 5) + Math.floor(y / 5) * 3) % 7);
    regions.addSurface([at(x, y), at(x + 1, y), at(x + 1, y + 1)], paint);
    regions.addSurface([at(x, y), at(x + 1, y + 1), at(x, y + 1)], paint);
    if (y % 5 === 0) regions.addBoundary([at(x, y), at(x + 1, y)]);
    if (x % 5 === 0) regions.addBoundary([at(x, y), at(x, y + 1)]);
  }
});
report("scatter", (regions) => {
  const near = (spread: number): [[number, number, number], [number, number, number], [number, number, number]] => {
    const x = below(49920) / 32 - 780, y = below(37120) / 32 - 580, depth = below(1000);
    const point = (): [number, number, number] => [x + below(spread) / 16, y + below(spread) / 16, depth];
    return [point(), point(), point()];
  };
  for (let i = 0; i < 100_000; i++) regions.addSurface(near(256), i % 9);
  for (let i = 0; i < 20_000; i++) { const [a, b] = near(512); regions.addBoundary([a, b]); }
});
