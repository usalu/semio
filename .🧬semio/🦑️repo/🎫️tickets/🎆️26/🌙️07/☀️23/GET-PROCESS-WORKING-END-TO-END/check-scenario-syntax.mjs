import { readFileSync } from "node:fs";
import { Script } from "node:vm";
let bad = 0, steps = 0;
for (const file of process.argv.slice(2)) {
  const scenario = JSON.parse(readFileSync(file, "utf8"));
  const names = new Set();
  for (const [i, step] of scenario.entries()) {
    steps++;
    if (names.has(step.name)) { console.log(`${file}:${i + 1} duplicate step name ${step.name}`); bad++; }
    names.add(step.name);
    for (const field of ["js", "until", "pointer", "input"]) {
      if (!(field in step)) continue;
      try { new Script(step[field]); } catch (error) { console.log(`${file}:${i + 1} ${step.name} ${field}: ${error.message}`); bad++; }
    }
  }
}
console.log(`${steps} steps, ${bad} problems`);
process.exit(bad ? 1 : 0);
