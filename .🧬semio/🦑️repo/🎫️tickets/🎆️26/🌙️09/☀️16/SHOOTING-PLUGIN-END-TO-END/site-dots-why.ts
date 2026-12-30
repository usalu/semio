/** 🔬️ Shows every classified segment around the isolated short chains: `bun site-dots-why.ts`. */
import { Cleanup } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧹️line-cleanup/🟦️.ts";

const seen: [number, number, number, number, string][] = [];
const insert = Cleanup.prototype.insertEnds;
Cleanup.prototype.insertEnds = function (px, py, qx, qy, lineClass, source) {
  seen.push([px, py, qx, qy, lineClass]);
  return insert.call(this, px, py, qx, qy, lineClass, source);
};
const { draw } = await import("./site-dots-probe.ts");
for (const [elevation, azimuth] of [[0.75, 0.8], [0.75, 0.5]] as const) {
  seen.length = 0;
  const { short } = await draw(elevation, azimuth);
  for (const { points } of short.filter((chain) => !chain.touches).slice(0, 4)) {
    const [x, y] = points[0]!;
    console.log(`chain ${points.map((p) => p.join(",")).join(" ")}`);
    for (const [ax, ay, bx, by, lineClass] of seen) if (Math.min(Math.hypot(ax - x!, ay - y!), Math.hypot(bx - x!, by - y!)) < 2.5) console.log(`   ${lineClass} ${[ax, ay].map((v) => v.toFixed(3))} ${[bx, by].map((v) => v.toFixed(3))} length ${Math.hypot(bx - ax, by - ay).toFixed(3)}`);
  }
}
