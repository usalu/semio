/** 🔁 Verifies the pending R361 source install can precede R366 without changing its artifact inputs. */
import * as fs from "node:fs";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { expect, mock, test } from "bun:test";

const original = fs.readFileSync.bind(fs);
const fsExports = { ...fs };
const hash = (value: string) => createHash("sha256").update(value).digest("hex");
const generated = resolve(import.meta.dirname, "🗑️generated");
const prior = JSON.parse(original(resolve(generated, "ifc-standalone-r361-plan.json"), "utf8")).files[0];
const frozen = JSON.parse(original(resolve(generated, "ifc-standalone-r366-plan.json"), "utf8"));
const app = resolve(prior.file);

test("landing R361 changes only the R366 app source preimage", async () => {
  const { updates } = await import("./ifc-standalone-r361-portable.ts");
  const landed = updates.get(app)!;
  expect(hash(landed)).toBe(prior.after);
  mock.module("node:fs", () => ({
    ...fsExports,
    readFileSync(path: unknown, ...args: unknown[]) {
      if (typeof path === "string" && resolve(path) === app) {
        return args[0] === "utf8" ? landed : Buffer.from(landed);
      }
      return Reflect.apply(original, undefined, [path, ...args]);
    },
  }));
  try {
    expect((await import("node:fs")).readFileSync(app, "utf8")).toBe(landed);
    const { plan } = await import("./ifc-standalone-r366-portable.ts");
    expect(plan).toEqual(frozen.files.map((entry: { file: string }) =>
      resolve(entry.file) === app ? { ...entry, before: prior.after } : entry));
  } finally { mock.restore(); }
});
