import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync, mkdirSync, symlinkSync, writeFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { cargoProvenanceSourceV1 } from "../🟦️.ts";
import fixture from "./mirror-source.json" with { type: "json" };

test("only exact declared mirror links project to authored source", () => {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "mirror-source-")), mirror = join(root, ".cache/w/0123456789");
  try {
    mkdirSync(join(root, "source"), { recursive: true });
    mkdirSync(mirror, { recursive: true });
    writeFileSync(join(root, "source/file.rs"), "source");
    writeFileSync(join(mirror, ".semio-mirror.json"), JSON.stringify({ schema: "semio.cargo.closed-workspace-mirror/v1", root }));
    symlinkSync(join(root, "source"), join(mirror, "source"), process.platform === "win32" ? "junction" : "dir");
    const roots = { repository: root, build: join(root, "build"), cargoHome: join(root, "cargo") };
    const outputs = [cargoProvenanceSourceV1(join(mirror, "source/file.rs"), roots)];
    writeFileSync(join(mirror, "Cargo.toml"), "generated");
    outputs.push(cargoProvenanceSourceV1(join(mirror, "Cargo.toml"), roots));
    symlinkSync(join(root, "source"), join(mirror, "wrong"), process.platform === "win32" ? "junction" : "dir");
    outputs.push(cargoProvenanceSourceV1(join(mirror, "wrong/file.rs"), roots));
    writeFileSync(join(mirror, ".semio-mirror.json"), "{}");
    outputs.push(cargoProvenanceSourceV1(join(mirror, "source/file.rs"), roots));
    const db = new Database(":memory:");
    try { fixture.forEach((row, index) => {
      const oracle = db.query("select ?1 and ?2 and ?3 as admitted").get(row.marker, row.exact, row.link) as { admitted: number };
      expect(outputs[index], row.name).toBe(row.expected);
      expect(Boolean(oracle.admitted), row.name).toBe(!row.expected.startsWith(".cache/"));
    }); } finally { db.close(); }
  } finally { rmSync(root, { recursive: true, force: true }); }
});
