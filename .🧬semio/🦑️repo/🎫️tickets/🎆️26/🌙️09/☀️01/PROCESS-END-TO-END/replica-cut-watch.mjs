import { readFile, stat } from "node:fs/promises";

const file = ".cache/f/replica-cut.json";
const watchMs = Number(process.argv[2] ?? "150000");
if (!Number.isSafeInteger(watchMs) || watchMs < 1 || watchMs > 600000) {
  throw new Error("Provide a replica watch duration from 1 to 600000 ms");
}
const until = Date.now() + watchMs;
do {
  try {
    const before = await stat(file);
    const value = JSON.parse(await readFile(file, "utf8"));
    const after = await stat(file);
    const age = Date.now() - value.wallMs;
    if (before.ino === after.ino && before.mtimeMs === after.mtimeMs && value.version === 1 && value.origin === "g1-m03" && Number.isFinite(age) && age >= 0) {
      console.log(JSON.stringify({ ageMs: age }));
      if (age <= 20000) process.exit(0);
    } else console.log(JSON.stringify({ ageMs: null }));
  } catch { console.log(JSON.stringify({ ageMs: null })); }
  await new Promise(resolve => setTimeout(resolve, 3000));
} while (Date.now() < until);
process.exit(2);
