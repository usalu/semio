import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { cargoFingerprintV1 } from "../../🟦️.ts";
import fixture from "../../🦀️source/🧫️fixtures/🔣️.json" with { type: "json" };
import { cargoFingerprintInWorkerV1 } from "../🟦️.ts";

test("the Cargo worker returns its resolved fingerprint after reading source", async () => {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "cargo-fingerprint-worker-"));
  try {
    for (const [file, content] of Object.entries(fixture.files)) {
      const path = join(root, file);
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, content);
    }
    writeFileSync(join(root, "Cargo.toml"), '[workspace]\nmembers = ["crates/a", "crates/b"]\n');
    const args = ["cargo", "--", "test", "--package", "a"];
    const expected = await cargoFingerprintV1(root, root, args, {});
    expect(expected).toMatch(/^[a-f0-9]{64}$/u);
    expect(await cargoFingerprintInWorkerV1(root, root, args, {})).toBe(expected);
    writeFileSync(join(root, "crates/a/src/lib.rs"), "pub fn a() -> bool { true }\n");
    const changed = await cargoFingerprintInWorkerV1(root, root, args, {});
    expect(changed).not.toBe(expected);
    expect(changed).toBe(await cargoFingerprintV1(root, root, args, {}));
  } finally { rmSync(root, { recursive: true, force: true }); }
});
