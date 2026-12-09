import { readFileSync } from "node:fs";
const pats = readFileSync(process.argv[2], "utf8").split("\n").filter(Boolean);
const files = readFileSync(process.argv[3], "utf8").split("\n").filter((f) => /\.(ts|mjs|cjs|py)$/u.test(f));
let n = 0;
for (const f of files) {
  const lines = readFileSync(f, "utf8").split("\n");
  lines.forEach((line, i) => {
    const hit = pats.find((p) => line.includes(p));
    if (!hit) return;
    if (/\bError\(|refuse\w+V1\(|sayV1\(|say\w+V1\(|console\.|stderr\.write|stdout\.write|^\s*(\/\/|\*|\/\*)/u.test(line) && !/toThrow|toMatch|toContain|message|rejects|toBe\(/u.test(line)) return;
    n++;
    console.log(`${f.split("/").slice(-4).join("/")}:${i + 1}  [${hit.slice(0, 50)}]  ${line.trim().slice(0, 150)}`);
  });
}
console.log(n);
