/** ⏱️ Total time and longest single step of the mesh topology build: closed, seamed and open meshes. Argument: kernel path (default the port's). */
import * as THREE from "three";

const { MeshTopologyBuilder } = await import(process.argv[2] ?? "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🕸️mesh-topology/🟦️.ts");
const soup = (geometry) => {
  const source = geometry.index ? geometry.toNonIndexed() : geometry;
  const position = source.getAttribute("position");
  return Array.from({ length: position.count / 3 }, (_, face) => [0, 1, 2].map((corner) => [position.getX(face * 3 + corner), position.getY(face * 3 + corner), position.getZ(face * 3 + corner)]));
};
const welded = (triangles) => triangles.map((t) => t.map((p) => p.map((v) => Math.round(v * 1e5) / 1e5 + 0)));
const sphere = soup(new THREE.SphereGeometry(10, 250, 201));
const meshes = { "closed sphere": welded(sphere), "three sphere (open seam)": sphere, "closed sphere over an open quad": [...welded(sphere), ...soup(new THREE.PlaneGeometry(40, 40).translate(0, 0, -12))], "open terrain": soup(new THREE.PlaneGeometry(100, 100, 224, 224)) };
for (const [name, triangles] of Object.entries(meshes)) {
  const totals = [], longest = [];
  for (let run = 0; run < 3; run++) {
    const builder = new MeshTopologyBuilder();
    for (const triangle of triangles) builder.add(triangle);
    let total = 0, worst = 0, topology;
    while (!topology) {
      const start = performance.now();
      topology = builder.step(Number(process.env.BUDGET ?? 1024));
      const spent = performance.now() - start;
      total += spent;
      worst = Math.max(worst, spent);
    }
    totals.push(total);
    longest.push(worst);
    if (run === 2) console.log(name, "triangles", triangles.length, "edges", topology.edges, "total_ms", totals.map((v) => v.toFixed(0)).join("/"), "longest_step_ms", longest.map((v) => v.toFixed(1)).join("/"));
  }
}
