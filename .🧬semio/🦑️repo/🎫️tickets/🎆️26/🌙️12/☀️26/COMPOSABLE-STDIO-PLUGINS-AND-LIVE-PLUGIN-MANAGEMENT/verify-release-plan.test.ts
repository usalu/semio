import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { fileURLToPath } from "node:url";
import group from "./plugin-3d-group.json";

test("the ordered descriptor gate includes the mounted Play host and transitive prerequisites", async () => {
  const script = new URL("verify-release-publication.ts", import.meta.url);
  const process = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", fileURLToPath(script), "--check-plan"], { stdout: "pipe", stderr: "inherit" });
  const result = await new Response(process.stdout).text();
  expect(await process.exited).toBe(0);
  const owners = /^Follow-on descriptor owners (.+)$/mu.exec(result)?.[1]?.split(", ");
  expect(owners).toBeDefined();
  using db = new Database(":memory:");
  const row = db.query("SELECT json_group_array(value) AS owners FROM (SELECT value FROM json_each(?1) ORDER BY value)")
    .get(JSON.stringify([...group.owners.map(owner => owner.id), "animate", "space", "flow", "sourcing"])) as { owners: string };
  expect(owners?.sort()).toEqual(JSON.parse(row.owners));
}, 45_000);
