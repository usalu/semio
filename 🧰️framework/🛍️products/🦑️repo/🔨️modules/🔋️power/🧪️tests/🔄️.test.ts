import { test } from "node:test";
import assert from "node:assert/strict";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { monitor } from "../🟦️.ts";
import cases from "./🔄️.json" with { type: "json" };

for (const { scenario, cycles, pending } of cases)
  test(scenario, async () => {
    const store = mkdtempSync(join(process.env.POWER_TEST_ROOT ?? tmpdir(), "power-"));
    try {
      const root = join(store, "v1", "fleet", "power"),
        target = "g1-m04",
        auth = join(store, "authority");
      mkdirSync(root, { recursive: true });
      const observers = ["g1-server", "g1-m01", "g1-m02"],
        outlet = { id: "shellypstripg4-000000000001", host: "192.168.1.1", channel: 1, name: "workstation" };
      writeFileSync(
        join(root, "inventory.json"),
        JSON.stringify({ observers, outlets: [outlet, { ...outlet, channel: 0, name: "other" }] }),
      );
      if (scenario !== "missing authority")
        writeFileSync(
          auth,
          JSON.stringify({
            passwords: { [outlet.id]: "test-only" },
            bindings: [{ ...outlet, target, maxWatts: 3, restartVerified: true }],
          }),
          { mode: 0o600 },
        );
      if (scenario === "target maintenance marker") {
        mkdirSync(join(root, "maintenance"));
        writeFileSync(join(root, "maintenance", target), "");
      }
      if (scenario === "global maintenance") writeFileSync(join(root, "paused"), "");
      if (scenario === "other recovery pending")
        writeFileSync(join(root, "fleet.attempt"), JSON.stringify({ target: "g1-m09", at: 900000 }));
      const returning = scenario === "healthy worker returns" || scenario === "worker service absent";
      let now = 1000000,
        sent = 0,
        maintenance = false;
      const ports: Parameters<typeof monitor>[3] = {
        now: () => now,
        readDevice: async (plugs) => {
          assert.deepEqual(
            plugs.map((p) => p.channel),
            [1, 0],
          );
          return new Map(plugs.map((p) => [p.channel, { on: true, safe: true, generation: 4, watts: p.channel === 1 ? 2 : 100 }]));
        },
        evidence: async () =>
          returning && sent > 0
            ? { offline: false, idle: false, healthy: true, at: now, maintenance }
            : { offline: true, idle: true, healthy: false, maintenance, at: 800000 },
        cyclePlug: async (_plug, _max, _signal, before) => {
          if (scenario === "device preflight failed") throw Error("unsafe reading");
          maintenance = scenario === "maintenance during digest";
          await before!();
          sent++;
          if (scenario === "lost acknowledgement") throw Error("transport lost");
        },
      };
      const controllers = () => observers.slice(0, 2).map((self) => monitor(store, self, auth, ports));
      let pair = controllers();
      for (let turn = 0; turn < (returning ? 70 : 48); turn++, now += 15000) {
        if (turn === 24 && scenario === "controller restart") pair = controllers();
        writeFileSync(
          join(root, target + ".heartbeat"),
          JSON.stringify({
            self: target,
            at: scenario === "target still reporting" ? now : 800000,
            idle: scenario !== "work in progress",
            restart: scenario !== "no restart proof",
          }),
        );
        if (returning && sent > 0) {
          const dir = join(store, "v1", "origins", target);
          mkdirSync(dir, { recursive: true });
          const roles = ["fleet-mesh", "build-agent"].map((name) => ({
            name,
            state: scenario === "healthy worker returns" ? "running" : "off",
            recordAgeMs: 1000,
            startedMs: 1320000,
          }));
          writeFileSync(
            join(dir, "sidecars.json"),
            JSON.stringify({ originId: target, wallMs: now, gate: { healthy: true, store: "ok" }, roles }),
          );
        }
        await Promise.all(pair.map((round) => round(new AbortController().signal)));
      }
      assert.equal(sent, cycles);
      if (pending !== undefined) assert.equal(existsSync(join(root, "fleet.attempt")), pending);
      if (returning) assert.equal(existsSync(join(root, "fleet.attempt")), scenario === "worker service absent");
      for (const who of observers.slice(0, 2)) assert(!readFileSync(join(root, who + ".jsonl"), "utf8").includes("test-only"));
    } finally {
      rmSync(store, { recursive: true, force: true });
    }
  });
