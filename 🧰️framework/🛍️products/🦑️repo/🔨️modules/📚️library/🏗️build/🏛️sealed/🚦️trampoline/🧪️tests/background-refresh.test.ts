import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import { rmSync } from "node:fs";
import { makeFixtureWorkspaceV1 } from "../../🧪️tests/🧫️fixtures/🟦️.ts";
import type { DiskWatermarkStateV1 } from "../../../🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import policy from "../../🔣️.json" with { type: "json" };
import { refreshWithCapacityV1 } from "../📟️refresh.ts";
import cases from "./background-refresh.json" with { type: "json" };

test("optional refresh launches only through new native custody", async () => {
  using db = new Database(":memory:");
  const oracle = db.query("SELECT ?1 AND ?2 AND NOT(?3 IS 'hard' AND ?4) AND NOT ?5 AS admit");
  const root = makeFixtureWorkspaceV1();
  try {
    for (const row of cases) {
      expect(Boolean((oracle.get(Number(row.registered), Number(row.capacity), row.disk, Number(row.enforce), Number(row.cancelled)) as {admit: number}).admit), row.name).toBe(row.admit);
      const owner = new AbortController();
      if (row.cancelled) owner.abort();
      const environment = {
        SEMIO_TOOL_REPO: row.registered ? resolve(root, "repo") : undefined,
        SEMIO_HOST_CAPACITY: row.capacity ? undefined : "off",
        SEMIO_HOST_CAPACITY_DIRECTORY: root,
        SEMIO_HOST_CAPACITY_GRANT: "foreground-grant", SEMIO_HOST_CAPACITY_PLAN: "foreground-plan",
        SEMIO_HOST_CAPACITY_HANDOVER: "foreground-handover", SEMIO_AGENT_SESSION_DIRECTORY: root,
        SEMIO_HOST_CAPACITY_REQUESTER:"foreground-requester",SEMIO_SCHEDULED_JOB:"foreground-job",
      };
      let calls = 0;
      const status = await refreshWithCapacityV1("repo-door.ts", ["repo", "capacity", "status"], "de", environment, owner.signal, {
        idle: () => true,
        disk: () => row.disk === null ? null : { enabled: true, mode: row.enforce ? "enforce" : "observe", level: row.disk } as DiskWatermarkStateV1,
        run: async (directory, grant, flags, command, child, _cwd, signal, started) => {
          calls++;
          expect(directory).toBe(root);
          expect(grant.language).toBe("de");
          expect(flags).toEqual([`--memory=${policy.promotion.verify.publication.segmentMegabytes}`, `--class=${policy.light.refreshClass}`, "--elastic"]);
          expect(command).toEqual([process.execPath, "repo-door.ts", "repo", "capacity", "status"]);
          expect(child[policy.modeVariable]).toBe("promote");
          expect(child.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();
          expect(child.SEMIO_HOST_CAPACITY_PLAN).toBeUndefined();
          expect(child.SEMIO_HOST_CAPACITY_HANDOVER).toBeUndefined();
          expect(child.SEMIO_HOST_CAPACITY_REQUESTER).toBeUndefined();
          expect(child.SEMIO_SCHEDULED_JOB).toBeUndefined();
          started?.();
          owner.abort();
          expect(signal.aborted).toBe(true);
          return 23;
        },
      });
      expect(calls, row.name).toBe(Number(row.admit));
      expect(status, row.name).toBe(row.admit ? 23 : 75);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test.each([
  ["repo","tools","exec","--light","python3"],
  ["repo","fleet","status","--section=hosts","--state=free"],
  ["repo","fleet","why-not-ready","g1-m21"],
].map(argv=>({argv,command:argv.slice(1).join(" ")})))("a detached worker declines $command before consulting the host gate", async ({argv}) => {
  let sampled=0;
  const result=await refreshWithCapacityV1("repo-door.ts",argv,"en",{
    SEMIO_TOOL_REPO:resolve("repo"),SEMIO_HOST_CAPACITY_DIRECTORY:resolve("fixture"),
  },new AbortController().signal,{idle:()=>{sampled++;return true;}});
  expect(result).toBe(75);
  expect(sampled).toBe(0);
});
