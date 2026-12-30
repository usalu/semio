import { readFileSync } from "node:fs";
import { z } from "zod";

const cases = z.array(z.object({ frames: z.number().int().nonnegative(), bytes: z.number().int().nonnegative(), admitted: z.boolean() }).strict()).parse(JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/replay-batch.json", "utf8")));
for (const { frames, bytes, admitted } of cases) {
  const actual = frames >= 1 && frames <= 4096 && bytes >= frames && bytes <= 134217728 && bytes <= frames * 67108864;
  if (actual !== admitted) throw new Error(`extent mismatch: ${frames}, ${bytes}`);
}
console.log(`Validated ${cases.length} replay batch extent cases with Zod and an independent predicate.`);
