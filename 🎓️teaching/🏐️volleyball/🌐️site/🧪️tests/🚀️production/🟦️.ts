/** 🌐️ The production browser route binds the canonical deployment and never falls back to a local artifact.
 * @see ../📱️viewports/🥒️.feature */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { assertProductionResponse, productionVerification } from "../../🚀️deploy/🎭️production/🟦️.ts";

describe("production browser verification", () => {
  it("routes to the canonical HTTPS origin without a local artifact and restores the caller's environment", async () => {
    const env: Record<string, string | undefined> = { TEACHING_VOLLEYBALL_URL: "http://localhost:9000", TEACHING_VOLLEYBALL_ARTIFACT: "/old/artifact" };
    let ran = false;
    await productionVerification(env, async () => {
      ran = true;
      const target = new URL(env.TEACHING_VOLLEYBALL_URL!);
      expect(target.protocol).toBe("https:");
      expect(target.hostname).toBe("volleyball.semio-tech.com");
      expect(target.pathname).toBe("/");
      expect(env.TEACHING_VOLLEYBALL_ARTIFACT).toBeUndefined();
    });
    expect(ran).toBe(true);
    expect(env).toEqual({ TEACHING_VOLLEYBALL_URL: "http://localhost:9000", TEACHING_VOLLEYBALL_ARTIFACT: "/old/artifact" });
  });
  it("rejects unsuccessful or redirected production responses using the platform URL parser", () => {
    expect(() => assertProductionResponse("https://volleyball.semio-tech.com/", 200)).not.toThrow();
    expect(() => assertProductionResponse("http://volleyball.semio-tech.com/", 200)).toThrow();
    expect(() => assertProductionResponse("https://other.example/", 200)).toThrow();
    expect(() => assertProductionResponse("https://volleyball.semio-tech.com/", 503)).toThrow();
    expect(() => assertProductionResponse("https://volleyball.semio-tech.com/", undefined)).toThrow();
  });
  it("propagates failure and restores absent environment values", async () => {
    const env: Record<string, string | undefined> = {};
    await expect(productionVerification(env, async () => { throw new Error("unreachable"); })).rejects.toThrow("unreachable");
    expect(env).toEqual({});
  });
  it("registers the target without a build dependency and retains the artifact browser target", () => {
    const root = new URL("../../📦️packages/🟦️typescript/", import.meta.url);
    const project = JSON.parse(readFileSync(new URL("📋️project.json", root), "utf8"));
    expect(project.targets["test-production"].options.command).toBe("repo ./📜️script.ts test-production");
    expect(project.targets["test-production"].dependsOn).toBeUndefined();
    expect(project.targets["test-production"].cache).toBe(false);
    expect(project.targets["test-browser"].dependsOn).toContain("build");
    const router = readFileSync(new URL("📜️script.ts", root), "utf8");
    expect(router).toContain('.register("test-production", ProductionTestScript)');
  });
});
