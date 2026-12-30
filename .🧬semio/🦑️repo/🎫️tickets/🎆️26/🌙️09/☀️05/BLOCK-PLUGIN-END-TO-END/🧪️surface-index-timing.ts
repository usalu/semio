import { mkdir, writeFile } from "node:fs/promises";
import { cpus, loadavg } from "node:os";
import { join } from "node:path";
import { chromium } from "playwright";

const root = join(import.meta.dirname, "..", "..", "..", "..", "..", "..", "..");
const host = join(root, "🧰️framework", "🛍️products", "💻️os", "🔨️modules", "📺️renderer", "🧑‍🎨engine", "🧱️elements", "🌐️World3dHost");
const out = join(import.meta.dirname, "🗑️generated", "surface-index-timing");
await mkdir(out, { recursive: true });
const entry = join(out, "entry.ts");
await writeFile(entry, `
import { BufferGeometry, DoubleSide, Group, Mesh, MeshBasicMaterial, PerspectiveCamera, PlaneGeometry, Raycaster, Vector2, Vector3 } from "three";
import { worldMarkerSurfaceHitV1 } from ${JSON.stringify(join(host, "🧱️instance-layers", "🌪️vortex-markers", "🧲️surface-drag", "🟦️.ts"))};

const frame = () => new Promise<number>((resolve) => requestAnimationFrame(resolve));
const summary = (values: number[]) => {
  const sorted = [...values].sort((a, b) => a - b);
  const at = (share: number) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))]!;
  return { count: sorted.length, median: at(0.5), p95: at(0.95), max: sorted[sorted.length - 1]! };
};

async function measure(segments: number, moves: number) {
  const geometry = new PlaneGeometry(10, 10, segments, segments);
  const position = geometry.getAttribute("position");
  for (let at = 0; at < position.count; at++) position.setZ(at, Math.sin(position.getX(at) * 3) * Math.cos(position.getY(at) * 2) * 0.8);
  const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  const instance = new Group();
  instance.userData = { world3dInstanceRoot: true, world3dInstanceId: "part" };
  instance.add(mesh);
  const scene = new Group();
  scene.add(instance);
  const camera = new PerspectiveCamera(45, 1, 0.1, 100);
  camera.position.set(8, -8, 9);
  camera.up.set(0, 0, 1);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true);
  const caster = new Raycaster();
  let state = 1;
  const next = () => (state = (state * 48271) % 2147483647) / 2147483647;
  const ray = () => {
    caster.setFromCamera(new Vector2(next() * 1.2 - 0.6, next() * 1.2 - 0.6), camera);
    return { origin: caster.ray.origin.clone(), direction: caster.ray.direction.clone() };
  };
  const long: number[] = [];
  const observer = new PerformanceObserver((list) => { for (const item of list.getEntries()) long.push(item.duration); });
  observer.observe({ type: "longtask" });
  await frame();
  const started = performance.now();
  const building: number[] = [];
  const gaps: number[] = [];
  let shares = 0;
  let last = await frame();
  for (;;) {
    const before = performance.now();
    const read = worldMarkerSurfaceHitV1(scene, ray(), null);
    building.push(performance.now() - before);
    if (read.share === 1) break;
    shares++;
    const now = await frame();
    gaps.push(now - last);
    last = now;
  }
  const buildMs = performance.now() - started;
  const ready: number[] = [];
  let met = 0;
  for (let move = 0; move < moves; move++) {
    await frame();
    const line = ray();
    const before = performance.now();
    const read = worldMarkerSurfaceHitV1(scene, line, null);
    ready.push(performance.now() - before);
    if (read.hit) met++;
  }
  const oracle: number[] = [];
  let worst = 0;
  for (let turn = 0; turn < 10; turn++) {
    const line = ray();
    caster.set(line.origin, line.direction);
    const before = performance.now();
    const expected = caster.intersectObject(mesh)[0];
    oracle.push(performance.now() - before);
    const actual = worldMarkerSurfaceHitV1(scene, line, null).hit;
    if (Boolean(expected) !== Boolean(actual)) worst = Infinity;
    else if (expected && actual) worst = Math.max(worst, expected.point.distanceTo(new Vector3(...actual.position)));
  }
  observer.disconnect();
  return { triangles: geometry.index!.count / 3, buildMs, framesWhileBuilding: shares, frameGapWhileBuilding: summary(gaps), readWhileBuilding: summary(building), longTasks: long.length, longestTask: Math.max(0, ...long), perMove: summary(ready), movesHit: met, threeRaycasterPerRay: summary(oracle), worstDistanceFromThree: worst };
}
Object.assign(window, { measure });
`);
const built = await Bun.build({
  entrypoints: [entry],
  target: "browser",
  plugins: [{
    name: "ui-react-three-only",
    setup(build) {
      build.onResolve({ filter: /^@semio-tech\/ui-react$/ }, () => ({ path: "ui-react", namespace: "shim" }));
      build.onLoad({ filter: /.*/, namespace: "shim" }, () => ({ contents: `export * from ${JSON.stringify(join(root, "node_modules", "three", "build", "three.module.js"))}; export { MeshBVH } from ${JSON.stringify(join(root, "node_modules", "three-mesh-bvh", "src", "index.js"))};`, loader: "js" }));
      build.onResolve({ filter: /working-plane\/🧱️surface\/🟦️\.ts$/ }, () => ({ path: "surface", namespace: "constant" }));
      build.onLoad({ filter: /.*/, namespace: "constant" }, () => ({ contents: "export const SECTION_CUT_TOLERANCE = 1e-6;", loader: "js" }));
      build.onResolve({ filter: /^three$/ }, () => ({ path: join(root, "node_modules", "three", "build", "three.module.js") }));
    },
  }],
});
if (!built.success) throw new AggregateError(built.logs, "bundle failed");
const script = await built.outputs[0]!.text();
const browser = await chromium.launch({ headless: true, channel: process.env.SEMIO_CHROME_CHANNEL ?? "chrome" });
const results: unknown[] = [];
const loadBefore = loadavg();
try {
  const page = await browser.newPage();
  await page.setContent("<!doctype html><title>surface index timing</title>");
  await page.addScriptTag({ content: script, type: "module" });
  await page.waitForFunction(() => "measure" in window);
  for (let run = 0; run < 3; run++) results.push(await page.evaluate(() => (window as unknown as { measure: (segments: number, moves: number) => Promise<unknown> }).measure(500, 600)));
} finally {
  await browser.close();
}
const report = { machine: { cpus: cpus().length, model: cpus()[0]?.model, loadBefore, loadAfter: loadavg() }, results };
await writeFile(join(out, "result.json"), JSON.stringify(report, null, 2));
console.log(JSON.stringify(report, null, 2));
