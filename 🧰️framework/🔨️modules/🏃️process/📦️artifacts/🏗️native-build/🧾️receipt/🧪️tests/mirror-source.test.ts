import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync, mkdirSync, symlinkSync, writeFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { authoredCargoSourceV1, cargoProvenanceSourceV1 } from "../🟦️.ts";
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
    mkdirSync(join(root, "nested/crate"), { recursive: true });
    mkdirSync(join(mirror, "nested/crate"), { recursive: true });
    writeFileSync(join(root, "nested/crate/lib.rs"), "source");
    writeFileSync(join(root, "nested/crate/Cargo.toml"), "authored");
    symlinkSync(join(root, "nested/crate/lib.rs"), join(mirror, "nested/crate/lib.rs"), "file");
    writeFileSync(join(mirror, "nested/crate/Cargo.toml"), "generated");
    outputs.push(cargoProvenanceSourceV1(join(mirror, "nested/crate/lib.rs"), roots), cargoProvenanceSourceV1(join(mirror, "nested/crate/Cargo.toml"), roots));
    expect(authoredCargoSourceV1(join(mirror, "nested/crate/lib.rs"))).toBe(join(root, "nested/crate/lib.rs"));
    expect(authoredCargoSourceV1(join(mirror, "nested/crate/Cargo.toml"))).toBe(join(mirror, "nested/crate/Cargo.toml"));
    expect(authoredCargoSourceV1("nested/crate/lib.rs")).toBe("nested/crate/lib.rs");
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
