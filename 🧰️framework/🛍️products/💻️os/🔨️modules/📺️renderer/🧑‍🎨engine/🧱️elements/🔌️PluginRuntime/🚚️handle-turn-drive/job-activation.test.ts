import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const sources = {
  handleTurnDrive: new URL("./🟦️.ts", import.meta.url),
  wgpuTurnDrivers: new URL("../../../🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🟦️.ts", import.meta.url),
};

describe("spawned job activation authority", () => {
  for (const [name, url] of Object.entries(sources)) {
    it(`${name} hands ShardClient job calls a captured activation lease, never a bare actor id`, () => {
      const source = readFileSync(url, "utf8");
      const calls = [...source.matchAll(/\b(?:shardClient|client)\.(startJob|stepJob|cancelJob)\(([^,)]*)/g)];
      expect(calls.length).toBeGreaterThan(0);
      for (const [, verb, first] of calls) {
        expect(first, `${verb} first argument`).not.toMatch(/^\s*actorId\s*$/);
        expect(first, `${verb} first argument`).toMatch(/activation|leased/);
      }
      expect(source).toMatch(/captureActorActivation\(actorId\)/);
    });
  }
});
