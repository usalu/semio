import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import semver from "semver";
const cases = JSON.parse(readFileSync(fileURLToPath(new URL("native-direct-extension.cases.json", import.meta.url)), "utf8"));
for (const test of cases) {
  const projected = new Map(test.resident.map(row => [row.id, row]));
  projected.set(test.candidate.id, test.candidate);
  const accepted = [...projected.values()].every(row => row.deps.every(dependency => projected.has(dependency.id) && semver.satisfies(projected.get(dependency.id).version, dependency.version)));
  if (accepted !== test.accepted) throw new Error(test.name);
  console.log(test.name, accepted);
}
