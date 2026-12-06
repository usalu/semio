import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { renderCargoProfileConfigurationV1, cargoProfileInvocationArgumentsV1 } from "../../../../../🏗️build/🎚️mode/🦀️profile/🟦️.ts";
import { repositoryCargoHistoryProfileV1 } from "../🟦️.ts";
import cases from "./🔣️.json" with { type: "json" };

test("broker history uses the consumed profile and separates LTO choices", () => {
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const rendered = renderCargoProfileConfigurationV1({ version: 1, mode: row.mode, target: "wasm32-wasip2", producer: "artifact", operation: "build", compositions: row.compositions }, "🌎️hub/Cargo.toml", "repository");
      const args = cargoProfileInvocationArgumentsV1(["build"], rendered);
      const oracle = db.query("select ?1 || case when ?2='thin' then '' else '+lto-' || ?2 end history").get(row.mode, row.lto) as { history: string };
      expect<unknown>(rendered.plan.target.lto, row.name).toBe(row.lto);
      expect(oracle.history, row.name).toBe(row.history);
      expect(repositoryCargoHistoryProfileV1(args, rendered), row.name).toBe(oracle.history);
      expect(repositoryCargoHistoryProfileV1(["nextest", "run", "--cargo-profile", row.mode], rendered), row.name).toBe(oracle.history);
      expect(repositoryCargoHistoryProfileV1(["llvm-cov", "nextest", `--cargo-profile=${row.mode}`], rendered), row.name).toBe(oracle.history);
      expect(() => repositoryCargoHistoryProfileV1(["build", "--profile", row.mode === "prototype" ? "release" : "prototype"], rendered)).toThrow();
      expect(() => repositoryCargoHistoryProfileV1(args, null)).toThrow();
    }
    const browser = renderCargoProfileConfigurationV1({ version: 1, mode: "release", target: "wasm32-unknown-unknown", producer: "browser-module", operation: "build", selectedManifest: "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️component/📦️packages/🦀️rust/Cargo.toml" }, "Cargo.toml", "repository");
    expect(browser.plan.target.lto).toBe("off");
    expect(repositoryCargoHistoryProfileV1(cargoProfileInvocationArgumentsV1(["build"], browser), browser)).toBe("release+lto-off");
    expect(() => repositoryCargoHistoryProfileV1(["build", "--profile", "prototype"], browser)).toThrow();
    const native = renderCargoProfileConfigurationV1({ version: 1, mode: "prototype", target: "aarch64-apple-darwin", producer: "artifact", operation: "build" }, "Cargo.toml", "repository");
    expect(native.plan.target.lto).toBe("off");
    expect(repositoryCargoHistoryProfileV1(cargoProfileInvocationArgumentsV1(["build"], native), native)).toBe("prototype");
    const launcher = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8");
    expect(launcher).toContain("repositoryCargoHistoryProfileV1(compilerArgs,input.selections[0]!.configuration.profile)");
    expect(launcher).toContain("broker.registerPass({id:policy.pass,profile:historyProfile,");
    expect(launcher).toContain("admitted(graph,compilerArgs,historyProfile,compilerEnvironment,");
  } finally { db.close(); }
});
