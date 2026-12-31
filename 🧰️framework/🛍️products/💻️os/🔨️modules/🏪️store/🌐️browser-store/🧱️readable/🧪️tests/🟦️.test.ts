import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import cases from "./🔣️.json" with { type: "json" };
import { beyondStorageV1 } from "../🟦️.ts";

test("the browser ordinal limit agrees with an independent byte pattern", () => {
  const oracle = spawnSync(process.platform === "win32" ? "python" : "python3", ["-I", "-c", `
import json, re, sys
rows = json.load(sys.stdin)
pattern = re.compile(rb"edit-[0-9a-f]{16}#([0-9]+)")
print(json.dumps([any(int(match) >= 65536 for match in pattern.findall(b"x" * row["padding"] + row["suffix"].encode())) for row in rows]))
`], { input: JSON.stringify(cases), encoding: "utf8" });
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row => row.refused));
  for (const row of cases) expect(beyondStorageV1(new TextEncoder().encode("x".repeat(row.padding) + row.suffix)), row.name).toBe(row.refused);
});

test("checking a readable byte archive does not make a whole text copy", () => {
  const original = String.fromCharCode;
  let converted = 0;
  let refused: boolean;
  String.fromCharCode = (...codes) => { converted += codes.length; return original(...codes); };
  try { refused = beyondStorageV1(new Uint8Array(4 * 1024 * 1024)); }
  finally { String.fromCharCode = original; }
  expect(refused).toBe(false);
  expect(converted).toBe(0);
});
