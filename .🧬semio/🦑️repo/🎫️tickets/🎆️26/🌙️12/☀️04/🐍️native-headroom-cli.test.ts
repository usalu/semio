import { expect, test } from "bun:test";

async function run(lease: boolean) {
  const child = Bun.spawn([process.env.SEMIO_REPO_BINARY || "repo", "cache", "gc", "--dry-run", "--area=cargo-unit-hashes", "--store=.", "--language=en", ...(lease ? ["--lease"] : [])], { stdin: "pipe", stdout: "pipe", stderr: "pipe" });
  child.stdin.write('{"type":"invalid"}\n');
  child.stdin.end();
  const [stdout, stderr, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
  return { stdout, stderr, status };
}

test("malformed lease receives the native JSON refusal rather than ordinary GC", async () => {
  const result = await run(true);
  expect(result.status).toBe(2);
  expect(JSON.parse(result.stdout)).toEqual({ type: "refused", reason: "invalid-request" });
});

test("ordinary unit hash dry-run remains a non-protocol collection", async () => {
  const result = await run(false);
  expect(result.status).toBe(0);
  expect(result.stdout).toContain("cargo-unit-hashes");
  expect(result.stdout).not.toContain('"type":"refused"');
});
