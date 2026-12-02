const axioms = new Set(["propext", "Classical.choice", "Quot.sound"]);

/** 🔎️ Checks every theorem's report against the standard Lean axioms. */
export function verifyAxiomReports(output: string, theorems: readonly string[]): string[] {
  const expected = new Set(theorems.map((name) => `RealPartsOfPowers.${name}`));
  const remaining = new Set(expected);
  const reports: string[] = [];
  for (const report of output.matchAll(/^.*?'([^'\r\n]+)' (?:does not depend on any axioms|depends on axioms: \[([^\]]+)\])[ \t]*$/gmu)) {
    const [line, name] = report as [string, string, string?];
    if (!expected.has(name)) throw new Error(`Unexpected axiom report for ${name}`);
    if (!remaining.delete(name)) throw new Error(`Duplicate axiom report for ${name}`);
    const foreign = report[2]?.split(",").map((axiom) => axiom.trim()).filter((axiom) => !axioms.has(axiom)) ?? [];
    if (foreign.length > 0) throw new Error(`Non-standard axioms ${foreign.join(", ")}: ${line}`);
    reports.push(line);
  }
  if (remaining.size > 0) throw new Error(`Missing axiom reports for ${[...remaining].join(", ")}:\n${output}`);
  return reports;
}
