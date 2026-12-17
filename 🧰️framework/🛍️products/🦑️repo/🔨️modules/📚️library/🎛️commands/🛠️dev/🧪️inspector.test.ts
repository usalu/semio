import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🧪️inspector.json";
import { inspectorServerV1 } from "./inspector.ts";

test("inspector routes match the language-neutral cases and SQLite oracle", () => {
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const oracle = db.query("select case when json_extract(?1, '$[0]') = 'repo' and json_array_length(?1) = 1 then 'repo' when json_extract(?1, '$[0]') = 'inspector' and json_extract(?1, '$[1]') = 'os' and json_array_length(?1) = 2 then 'semio' end as server").get(JSON.stringify(row.segments)) as { server: string | null };
      expect(inspectorServerV1(row.segments)).toBe(row.server);
      expect(oracle.server).toBe(row.server);
    }
  } finally { db.close(); }
});

test("inspector validates the stdio config and its environment", async () => {
  const { inspectorConfigV1 } = await import("./inspector.ts");
  expect(inspectorConfigV1(fixture.target)).toEqual({ type: "stdio", command: "repo", args: ["a b"], env: { EXAMPLE: "value" } });
  for (const env of [null, [], { BAD: 1 }]) expect(() => inspectorConfigV1({ type: "stdio", command: "repo", args: [], env })).toThrow();
  expect(() => inspectorConfigV1(null)).toThrow();
});

test("inspector locates the pinned native Node installations", async () => {
  const { inspectorNodePathV1 } = await import("./inspector.ts");
  const { posix, win32 } = await import("node:path");
  expect(inspectorNodePathV1("linux", "24.22.3", "/home/a", {}, posix.join)).toBe("/home/a/.local/share/semio/node/v24.22.3/bin/node");
  expect(inspectorNodePathV1("darwin", "24.22.3", "/home/a", { XDG_DATA_HOME: "/data" }, posix.join)).toBe("/data/semio/node/v24.22.3/bin/node");
  expect(inspectorNodePathV1("win32", "24.22.3", "C:\\Users\\a", { LOCALAPPDATA: "C:\\Local" }, win32.join)).toBe("C:\\Local\\semio\\node\\v24.22.3\\node.exe");
});
