import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import cases from "./instance-stage-refusal.json" with { type: "json" };

const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation");
const { stageServeInstanceComponentV1 } = await import(join(root, "🪪️instance/🟦️.ts"));
const { ACTIVATION_RECEIPT_FILE } = await import(join(root, "🟦️.ts"));

test("instance stage refuses changed or missing bridge before receipt publication", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const box = mkdtempSync(join(generated, "stage-"));
  const sourceModuleRoot = join(box, "source"), modules = join(box, "modules"), activation = join(box, "activation");
  const source = join(sourceModuleRoot, "host"), bridge = "🌉️bridge.js";
  const layout = { variant: "sourcing", profile: "prototype" as const, modules, activation };
  const input = { sourceModuleRoot, pluginId: "host", directoryName: "host" };
  const db = new Database(":memory:");
  try {
    mkdirSync(source, { recursive: true });
    writeFileSync(join(source, bridge), "before");
    await stageServeInstanceComponentV1(layout, input);
    const receipt = readFileSync(join(activation, ACTIVATION_RECEIPT_FILE), "utf8");
    for (const row of cases.cases) {
      writeFileSync(join(source, bridge), "after");
      await expect(stageServeInstanceComponentV1(layout, { ...input, beforePublish: () => {
        const stage = readdirSync(modules).find(name => name.startsWith("host.") && name.endsWith(".stage"));
        if (!stage) throw Error("stage missing");
        const file = join(modules, stage, bridge);
        if (row.action === "change") writeFileSync(file, "tampered"); else rmSync(file);
      } })).rejects.toThrow();
      expect(readFileSync(join(activation, ACTIVATION_RECEIPT_FILE), "utf8")).toBe(receipt);
      expect(readFileSync(join(modules, "host", bridge), "utf8")).toBe("before");
      const preserved = db.query("select ? = ? and ? = ? as ok").get(receipt, readFileSync(join(activation, ACTIVATION_RECEIPT_FILE), "utf8"), "before", readFileSync(join(modules, "host", bridge), "utf8")) as { ok: number };
      expect(preserved.ok).toBe(1);
    }
  } finally { db.close(); rmSync(box, { recursive: true, force: true }); }
});
