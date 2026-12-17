/** 🧪 Replays the seven JSON findings through the authored declaration scanner. */
import {join} from "node:path";
const root = process.cwd();
const paths = (await Bun.file(join(import.meta.dir, "live-gate-declaration-findings.md")).text())
  .split("\n").flatMap(row => {
    const match = /^\| .([^|]+). \| \d+ \| json-config \|$/u.exec(row);
    return match === null ? [] : [match[1]!];
  });
const lawPath = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-declarations/🟦️.ts");
const {createDirectToolLawV1} = await import(lawPath);
const law = createDirectToolLawV1();
for (const path of new Set(paths)) {
  const findings = law.scanText(path, await Bun.file(join(root, path)).text());
  console.log(JSON.stringify({path, findings}));
}
