import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {compareLauncherVersionsV1, declaredLauncherVersionV1, launcherVerdictV1, requireCurrentLauncherV1, staleLauncherRefusalV1} from "../../🔖️current/🟦️.ts";
import policy from "../../🔖️current/🔣️.json" with {type: "json"};

const goCore = readFileSync(new URL("../../📦️packages/🐹️go/🏛️core/🐹️.go", import.meta.url), "utf8");

test("the launcher the checkout builds satisfies the minimum it declares", () => {
  const built = /const Version = "(\d+\.\d+\.\d+)"/u.exec(goCore)?.[1];
  expect(built).toBeDefined();
  expect(compareLauncherVersionsV1(built!, policy.minimumLauncher)).toBeGreaterThanOrEqual(0);
});

test("every launcher front end of the checkout declares the version of the Go launcher", () => {
  const rust = readFileSync(new URL("../../../⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs", import.meta.url), "utf8");
  expect(/^const VERSION: &str = "(\d+\.\d+\.\d+)";$/mu.exec(rust)?.[1]).toBe(declaredLauncherVersionV1(goCore));
});

test("the verdict follows the vector of installed launchers", () => {
  const rows: readonly (readonly [string, boolean, string, boolean?])[] = [
    ["repo launcher 1.0.0 (contract 1)\nruntime bun 1.4.2: ready", false, "1.0.0"],
    ["repo Launcher 1.0.0 (Vertrag 1)", false, "1.0.0"],
    [`repo launcher ${policy.minimumLauncher} (contract 1)`, true, policy.minimumLauncher],
    ["repo launcher 1.10.0 (contract 1)", true, "1.10.0"],
    ["repo launcher 2.0.0 (contract 2)", true, "2.0.0"],
    ["unknown command", false, "?"],
    ["", false, "?"],
    ["repo launcher 1.1.0 (contract 1), seed, runtime /b/bun, root /r\nrepo Launcher 1.1.0 (Vertrag 1), Starter-Seed, Laufzeit /b/bun, Wurzel /r", true, "1.1.0", true],
    ["repo launcher 1.1.0 (contract 1)\nruntime bun 1.4.2: ready, /b/bun", true, "1.1.0", false],
  ];
  for (const [output, current, installed, seed = false] of rows) expect(launcherVerdictV1(output, "1.1.0")).toEqual({current, installed, seed});
});

test("a stale launcher refuses the publication in both languages naming the installer, a missing or current one passes", () => {
  expect(() => requireCurrentLauncherV1(() => "repo launcher 1.0.0 (contract 1)")).toThrow(/older than this checkout needs/u);
  expect(staleLauncherRefusalV1("1.0.0", "linux")).toContain("🐚️.sh");
  const stale = (() => { try { requireCurrentLauncherV1(() => "repo launcher 1.0.0 (contract 1)"); } catch (error) { return error as {name: string; texts: {en: string; de: string}}; } })()!;
  expect(stale.name).toBe("StaleLauncherRefused");
  expect(stale.texts.en).toContain("rebuild the launcher first");expect(stale.texts.de).toContain("baue zuerst den Launcher neu");
  for (const language of ["en", "de"] as const) expect(stale.texts[language]).toContain("📥️install/");
  expect(staleLauncherRefusalV1("1.0.0", "win32")).toContain("🔵️.ps1");
  expect(staleLauncherRefusalV1("1.0.0")).not.toContain("{");
  expect(() => requireCurrentLauncherV1(() => undefined)).not.toThrow();
  expect(() => requireCurrentLauncherV1(() => `repo launcher ${policy.minimumLauncher} (contract 1)`)).not.toThrow();
});
