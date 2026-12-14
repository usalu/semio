/** 🧊️ The catalog rules of the three-views suite for named assets: missing views, the sweep over every pose and clip instant and the consistency of the default pose, at every authored scale.
 * Usage: `repo tools exec bun -- three-views.ts <slug>...`; exit code 1 on any finding. */
import { authoredScales, catalog, consistency, missingViews, queries, sweep } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️three-views/🟦️.ts";

let findings = 0;
for (const id of process.argv.slice(2)) {
  const asset = catalog([id])[0]!;
  for (const scale of authoredScales(asset)) {
    const found = [...missingViews(asset, scale).map((view) => `missing view ${view}`), ...sweep(asset, scale).map((f) => `sweep ${f.check}: ${f.message}`), ...consistency(asset, scale).map((f) => `consistency ${f.check}: ${f.message}`)];
    findings += found.length;
    console.log(`${id} 1:${scale}: ${queries(asset).length} poses and clip instants, ${found.length} finding(s)`);
    for (const line of found) console.log(`  ${line}`);
  }
}
process.exit(findings === 0 ? 0 : 1);
