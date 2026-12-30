/** 🏃️ Runs the scenarios of the world outline test directly and prints their projections: `bun run-test.ts`, for when the repo runner waits for capacity. */
import adapter from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🗺️world/🟦️.ts";

for (const [id, scenario] of Object.entries((adapter as any).scenarios ?? adapter)) {
  const started = performance.now();
  const { projection } = (scenario as any).subject({});
  console.log(id, Math.round(performance.now() - started), "ms", JSON.stringify(projection).slice(0, 200));
}
