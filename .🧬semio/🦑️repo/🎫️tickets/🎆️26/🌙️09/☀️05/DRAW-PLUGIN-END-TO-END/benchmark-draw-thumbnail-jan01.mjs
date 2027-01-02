import assert from "node:assert/strict";

const path = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️image/🔎️thumbnail/🟦️.ts";
const original = Bun.spawn(["repo", "tools", "exec", "--light", "git", "--", "show", `HEAD:${path}`], { stdout: "pipe", stderr: "ignore" });
const originalSource = await new Response(original.stdout).text();
assert.equal(await original.exited, 0);
const transpiler = new Bun.Transpiler({ loader: "ts" });
const load = async (source) => (await import(`data:text/javascript;base64,${Buffer.from(transpiler.transformSync(source)).toString("base64")}`)).thumbnail;
const baseline = await load(originalSource);
const candidate = await load(await Bun.file(path).text());
const source = index => [index & 255, (index >>> 9) & 255, (index * 17) & 255, ((index >>> 3) & 127) + 128];
const inputs = [[4096, 4096, 48], [16000, 2400, 48], [4096, 4096, 128], [73, 128, 48]];
for (const [width, height, edge] of inputs) {
  assert.deepEqual(candidate(width, height, edge, source), baseline(width, height, edge, source));
}
const time = (thumbnail) => {
  const start = performance.now();
  for (let iteration = 0; iteration < 32; iteration++) {
    for (const [width, height, edge] of inputs) thumbnail(width, height, edge, source);
  }
  return performance.now() - start;
};
time(candidate);
time(baseline);
const comparisons = Array.from({ length: 5 }, (_, iteration) => {
  if (iteration % 2 === 0) {
    const before = time(baseline);
    return [before, time(candidate)];
  }
  const after = time(candidate);
  return [time(baseline), after];
});
const median = values => values.sort((first, second) => first - second)[2];
console.log(JSON.stringify({ cases: inputs.length, previewsPerBatch: 128, baselineMs: median(comparisons.map(row => row[0])), candidateMs: median(comparisons.map(row => row[1])), comparisons }));
