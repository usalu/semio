import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { cargoFingerprintV1 } from "../../🟦️.ts";
import { cargoFingerprintInWorkerV1 } from "../🟦️.ts";
import fixture from "./worker.json" with { type: "json" };

test("the Cargo fingerprint worker sends the resolved digest", async () => {
  const root = await mkdtemp(join(tmpdir(), "cargo-fingerprint-"));
  const database = new Database(":memory:");
  try {
    await mkdir(join(root, "src"));
    await writeFile(join(root, "Cargo.toml"), fixture.manifest);
    await writeFile(join(root, "src", "lib.rs"), fixture.source);
    const args = Object.freeze([...fixture.args]);
    const expected = await cargoFingerprintV1(root, root, args, {});
    const actual = await cargoFingerprintInWorkerV1(root, root, args, {});
    const check = database.query<{ valid: number }, [string, number]>("SELECT length(?1) = ?2 AND ?1 NOT GLOB '*[^0-9a-f]*' valid");
    expect(check.get(actual, fixture.digestHexCharacters)?.valid).toBe(1);
    expect(actual).toBe(expected);
  } finally {
    database.close();
    await rm(root, { force: true, recursive: true });
  }
});
