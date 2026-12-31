import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import { createEnergyDevConfigV1 } from "../🏗️builder/🌐️vite/🧩️common.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("Energy serve and release use one unbranded entry and their own framework builders", async () => {
  const db = new Database(":memory:");
  try {
    let selected: any;
    const config = createEnergyDevConfigV1(((options: any) => { selected = options; return () => options; }) as any);
    const oracle = db.query("select json_extract(?,'$.browserEntry') value").get(JSON.stringify(fixture)) as { value: string };
    expect(selected.browserEntry.replaceAll("\\", "/")).toBe("/@fs/" + resolve(oracle.value).replaceAll("\\", "/"));
    expect(selected.brands).toEqual([]);
    expect(selected.browserSessionFactories).toEqual([]);
    expect(selected.site).toBeUndefined();
    expect(config()).toBe(selected);
    const declaration = JSON.parse(await readFile(fixture.ownerRoot + "/🧬️schema/🔣️.json", "utf8"));
    expect(declaration.viteConfig).toBe(fixture.serve);
    expect(declaration.releaseViteConfig).toBe(fixture.release);
    const serve = await readFile(fixture.serve, "utf8"), release = await readFile(fixture.release, "utf8");
    expect(serve).toContain("📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts");
    expect(release).toContain("🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts");
    const sources = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🧩️contribution-sources.mjs"));
    const admitted = sources.contributionSourcesV1(process.cwd(), fixture.ownerRoot + "/🧬️schema/🔣️.json");
    expect(admitted.sources).toContain(declaration.site);
    if (existsSync(declaration.site)) expect(() => sources.verifyContributionSourcesV1(process.cwd(), admitted)).not.toThrow();
    else expect(() => sources.verifyContributionSourcesV1(process.cwd(), admitted)).toThrow();
  } finally { db.close(); }
});
