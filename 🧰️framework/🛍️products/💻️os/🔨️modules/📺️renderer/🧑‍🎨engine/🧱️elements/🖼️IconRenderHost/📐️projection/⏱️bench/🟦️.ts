/** ⏱️ Bun timings of index build, line classification and mesh topology on the scene of the Rust benchmark. */
import { Occluders, type Point } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📐️line-visibility/🟦️.ts";
import { MeshTopologyBuilder } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🕸️mesh-topology/🟦️.ts";

/** 🌐️ A tilted sphere in screen units with its ground quad, `2 * longitudes * (latitudes - 1) + 2` triangles. */
function scene(latitudes: number, longitudes: number): [Point, Point, Point][] {
  const point = (latitude: number, longitude: number): Point => {
    const theta = Math.PI * latitude / latitudes, phi = 2 * Math.PI * (longitude % longitudes) / longitudes;
    let [x, y, z] = latitude === 0 ? [0, 1, 0] : latitude === latitudes ? [0, -1, 0] : [Math.sin(theta) * Math.cos(phi), Math.cos(theta), Math.sin(theta) * Math.sin(phi)];
    [y, z] = [Math.cos(0.4) * y! - Math.sin(0.4) * z!, Math.sin(0.4) * y! + Math.cos(0.4) * z!];
    [x, z] = [Math.cos(0.3) * x! + Math.sin(0.3) * z!, Math.cos(0.3) * z! - Math.sin(0.3) * x!];
    return [Math.fround(x! * 350), Math.fround(y! * 350), Math.fround(z! * 0.35)];
  };
  const triangles: [Point, Point, Point][] = [];
  for (let latitude = 0; latitude < latitudes; latitude++) for (let longitude = 0; longitude < longitudes; longitude++) {
    const a = point(latitude, longitude), b = point(latitude, longitude + 1), c = point(latitude + 1, longitude), d = point(latitude + 1, longitude + 1);
    if (latitude > 0) triangles.push([a, b, d]);
    if (latitude + 1 < latitudes) triangles.push([a, d, c]);
  }
  const ground: Point[] = ([[-480, -380, 0.6], [480, -380, 0.6], [480, 380, 0.6], [-480, 380, 0.6]] as const).map(([x, y, z]) => [x, y, Math.fround(z)]);
  triangles.push([ground[0]!, ground[1]!, ground[2]!], [ground[0]!, ground[2]!, ground[3]!]);
  return triangles;
}

const count = (items: Iterable<unknown>) => {
  let total = 0;
  for (const _ of items) total++;
  return total;
};

for (const [name, latitudes, longitudes] of [["10k", 51, 100], ["100k", 201, 250]] as const) {
  const triangles = scene(latitudes, longitudes);
  let start = performance.now();
  const occluders = new Occluders(1000, 800);
  for (const triangle of triangles) occluders.add(triangle);
  const index = performance.now() - start;
  start = performance.now();
  const builder = new MeshTopologyBuilder();
  for (const triangle of triangles) builder.add(triangle);
  let mesh = builder.step(1024);
  while (!mesh) mesh = builder.step(1024);
  const build = performance.now() - start;
  const facing = triangles.map(([a, b, c]) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]));
  start = performance.now();
  const counts = [count(mesh.creases(30)), count(mesh.boundaries()), count(mesh.silhouettes({ facing }))];
  const queries = performance.now() - start;
  start = performance.now();
  let spans = 0, length = 0;
  for (let edge = 0; edge < mesh.edges; edge++) {
    const [p, q] = mesh.points(edge);
    const scan = occluders.classify([p, q]);
    let step = scan.next();
    while (!step.done) step = scan.next();
    for (const span of step.value) {
      spans++;
      if (!span.hidden) length += (span.range[1] - span.range[0]) * Math.hypot(q[0] - p[0], q[1] - p[1]);
    }
  }
  const classify = performance.now() - start;
  console.log(`bun ${name} triangles=${triangles.length} index_ms=${index.toFixed(1)} classify_ms=${classify.toFixed(1)} topology_ms=${build.toFixed(1)} queries_ms=${queries.toFixed(1)} edges=${mesh.edges} spans=${spans} visible_px=${length.toFixed(0)} creases=${counts[0]} boundaries=${counts[1]} silhouettes=${counts[2]}`);
}
