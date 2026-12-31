import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { releaseRecordV1 } from "./📜️handoff-remodel-release.mjs";

const path = resolve(import.meta.dir, "🗑️generated", "candidate");
const file = "semio_hub_remodel_component.core.wasm";
const core = { pluginId: "remodel", file, path: resolve(path, "..", file), sha256: "a".repeat(64), bytes: 42 };
const record = { version: 1, owner: "os-dev:local-site-candidate:remodel:react", variant: "remodel", path, receiptSha256: "b".repeat(64), nativeCores: [core] };
const output = (row = record, destination = path) => [
  "capacity progress",
  JSON.stringify({ owner: "unrelated" }),
  JSON.stringify(row),
  "Local site remodel: " + destination,
].join("\n");

test("selects the exact authored release plus its independent native core", () => {
  expect(releaseRecordV1(output())).toEqual({ candidate: path, receipt: record.receiptSha256, core });
});

test("rejects ambiguous or mismatched release and core authorities", () => {
  const cases = [
    output() + "\n" + output(),
    output(record, resolve(path, "different")),
    output({ ...record, variant: "nest3d" }),
    output({ ...record, path: "candidate" }, "candidate"),
    output({ ...record, receiptSha256: "INVALID" }),
    output({ ...record, nativeCores: [core, core] }),
    output({ ...record, nativeCores: [{ ...core, path: resolve(path, "wrong.wasm") }] }),
    output({ ...record, nativeCores: [{ ...core, bytes: 1.5 }] }),
  ];
  for (const candidate of cases) expect(() => releaseRecordV1(candidate)).toThrow();
});
