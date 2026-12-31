/** 🧰 Verifies the integrated release can be prepared after R361 lands. */
import * as fs from "node:fs";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { expect, mock, test } from "bun:test";

const app = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const directory = resolve(import.meta.dirname, "🗑️generated");
const digest = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");
const independentRead = fs.readFileSync.bind(fs);
const baseline = JSON.parse(independentRead(resolve(directory, "ifc-standalone-r364-plan.json"), "utf8"));
const earlier = JSON.parse(independentRead(resolve(directory, "ifc-standalone-r361-plan.json"), "utf8"));
const exports = { ...fs };

test("R361 source preimage changes only the R364 preimage receipt", async () => {
  const { updates: r361 } = await import("./ifc-standalone-r361-portable.ts");
  const landed = r361.get(app)!;
  expect(digest(landed)).toBe(earlier.files[0].after);
  mock.module("node:fs", () => ({
    ...exports,
    readFileSync(file: unknown, ...args: unknown[]) {
      if (typeof file === "string" && resolve(file) === app) {
        const [encoding] = args;
        return encoding === "utf8" ? landed : Buffer.from(landed);
      }
      return Reflect.apply(independentRead, undefined, [file, ...args]);
    },
  }));
  try {
    expect((await import("node:fs")).readFileSync(app, "utf8")).toBe(landed);
    const { plan } = await import("./ifc-standalone-r364-portable.ts");
    expect(plan).toEqual(baseline.files.map((entry: { file: string }) =>
      resolve(entry.file) === app ? { ...entry, before: earlier.files[0].after } : entry));
  } finally { mock.restore(); }
});
