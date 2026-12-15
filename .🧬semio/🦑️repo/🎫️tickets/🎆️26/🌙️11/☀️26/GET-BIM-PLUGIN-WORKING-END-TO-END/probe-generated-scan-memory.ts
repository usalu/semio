const mb = () => { const m = process.memoryUsage(); return `rss=${(m.rss/1048576)|0} heap=${(m.heapUsed/1048576)|0} ext=${(m.external/1048576)|0}`; };
let peak = 0, label = "start";
setInterval(() => { const r = process.memoryUsage().rss / 1048576; if (r > peak) peak = r; if (r > 1500) { console.log("ABORT rss", r|0, "at", label); process.exit(3); } }, 50);
const step = (name: string) => { label = name; console.log(name.padEnd(30), mb(), "peak", peak|0); };
const root = process.cwd();
const g = await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts");
step("imports");
const mode = process.argv[2] ?? "nofeed";
let control: any = { report: (s: string) => step("report " + s) };
if (mode === "feed") {
  const { generatedScanPortsV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📡️scan-feed/🟦️.ts");
  control = { ...generatedScanPortsV1(root), ...control };
}
const out = await g.generatedPrerequisiteArgumentsV1(root, control);
step("done " + out.length);
console.log("PEAK", peak | 0);
process.exit(0);
