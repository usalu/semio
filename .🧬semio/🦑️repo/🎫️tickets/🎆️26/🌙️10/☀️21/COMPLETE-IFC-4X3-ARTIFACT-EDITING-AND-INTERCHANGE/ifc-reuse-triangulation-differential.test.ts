/** 🔬 Compare reused source topology against an isolated unpatched extraction. */
import { expect, test } from "bun:test";
import { fileURLToPath } from "node:url";

async function extract(mode: "reference" | "optimized") {
  const runner = fileURLToPath(new URL("./ifc-reuse-triangulation-differential-runner.ts", import.meta.url));
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", runner, mode], {
    stdout: "pipe", stderr: "pipe",
  });
  const [stdout, stderr, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
  expect(status, stderr || stdout).toBe(0);
  const result = stdout.split("\n").find(line => line.startsWith('{"full":'));
  expect(result).toBeDefined();
  return JSON.parse(result!);
}

test("mapped reflected nonuniform authored normals preserve reference output, grants and cancellation", async () => {
  const reference = await extract("reference");
  const optimized = await extract("optimized");
  expect(reference.full.diagnostics).toEqual([]);
  expect(reference.full.artifact).toHaveLength(2);
  expect(reference.full.artifact[0].normals).toHaveLength(8);
  expect(reference.full.artifact[0].normalIndices).toHaveLength(reference.full.artifact[0].indices.length);
  expect(reference.full.artifact[0].positions).not.toEqual(reference.full.artifact[1].positions);
  expect(reference.limits.some((entry: any) => entry.outcome.diagnostics.some((diagnostic: any) => diagnostic.severity === "error"))).toBe(true);
  expect(reference.limits.some((entry: any) => entry.outcome.artifact?.length === 2)).toBe(true);
  expect(reference.cancelled.code).toBe("io.cancelled");
  expect(optimized).toEqual(reference);
}, 60000);
