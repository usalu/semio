import { expect, test } from "bun:test";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { stageArtifacts } from "../../🟦️.ts";
import { privateRepositoryWorkspaceV1 } from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🟦️.ts";

const repository = await privateRepositoryWorkspaceV1();

/** ⚛️ While one publisher rewrites the executable, a loop of execs in another process always succeeds: no reader ever sees a missing or half-written binary. */
test("republishing an executable never exposes a missing or partial binary", async () => {
  const leaseRoot = resolve(repository.root, ".cache/b/l/m/data");
  mkdirSync(leaseRoot, { recursive: true });
  const root = mkdtempSync(join(leaseRoot, "atomic-")), leaseDirectory = join(root, "leases"), staging = join(root, "bin", "repo");
  mkdirSync(leaseDirectory, { recursive: true });
  const source = (generation: number) => {
    const path = join(root, `input-${generation}`);
    writeFileSync(path, `#!/bin/sh\nexit 0\n# ${"x".repeat(200000)} ${generation}\n`);
    chmodSync(path, 0o755);
    return path;
  };
  await stageArtifacts(staging, "atomic-test", new Map([["repo", source(0)]]), { leaseDirectory });
  const loop = Bun.spawn(["sh", "-c", `i=0; while [ $i -lt 400 ]; do ${JSON.stringify(join(staging, "repo"))} || { echo failed:$i; exit 1; }; i=$((i+1)); done`], { stdout: "pipe", stderr: "pipe" });
  for (let generation = 1; generation <= 60; generation++) await stageArtifacts(staging, "atomic-test", new Map([["repo", source(generation)]]), { leaseDirectory });
  writeFileSync(join(root, "stop"), "");
  const code = await loop.exited;
  expect(await new Response(loop.stdout).text()).toBe("");
  expect(code).toBe(0);
  expect(spawnSync(join(staging, "repo")).status).toBe(0);
  rmSync(root, { recursive: true, force: true });
}, 120000);
