import { python } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🐍️.ts";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { digestOf, inputsOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️volumes-thermal/🟦️.ts";

const cli = process.argv[2]!;
const out = process.argv[3]!;
const dir = mkdtempSync(join(tmpdir(), "thermal-dump-"));
const stored = inputsOf().map((m) => {
  const input = join(dir, `${m.name}.json`);
  writeFileSync(input, JSON.stringify({ regions: m.regions, eps: m.eps }));
  const reference = JSON.parse(python(cli, "geometry", [input])) as Record<string, { area: number }>;
  return { ...m, digest: digestOf(m), referenceM2: Object.fromEntries(Object.entries(reference).map(([k, v]) => [k, v.area])) };
});
writeFileSync(out, JSON.stringify(stored));
console.log(stored.map((s) => `${s.name} ${JSON.stringify(s.owned)} ${JSON.stringify(s.referenceM2)}`).join("\n"));
