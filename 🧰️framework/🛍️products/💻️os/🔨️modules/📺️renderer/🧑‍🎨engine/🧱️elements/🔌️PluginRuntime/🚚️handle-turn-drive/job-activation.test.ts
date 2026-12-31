import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const sources = {
  handleTurnDrive: {
    path: "./🟦️.ts",
    leaseSource: /captureActorActivation\(actorId\)/,
  },
  wgpuTurnDrivers: {
    path: "../../../🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🟦️.ts",
    leaseSource: /const jobActivation = requireUiRoute\(instanceId\)\.lifecycle\.activation;[\s\S]*?portFor\(jobActivation\)/,
  },
};

describe("spawned job activation authority", () => {
  for (const [name, { path, leaseSource }] of Object.entries(sources)) {
    it(`${name} hands ShardClient job calls a captured activation lease, never a bare actor id`, () => {
      const source = readFileSync(join(import.meta.dirname, path), "utf8");
      const calls = [...source.matchAll(/\b(?:shardClient|client)\.(startJob|stepJob|cancelJob)\(([^,)]*)/g)];
      expect(calls.length).toBeGreaterThan(0);
      for (const [, verb, first] of calls) {
        expect(first, `${verb} first argument`).not.toMatch(/^\s*actorId\s*$/);
        expect(first, `${verb} first argument`).toMatch(/activation|leased/);
      }
      expect(source).toMatch(leaseSource);
    });
  }
});
