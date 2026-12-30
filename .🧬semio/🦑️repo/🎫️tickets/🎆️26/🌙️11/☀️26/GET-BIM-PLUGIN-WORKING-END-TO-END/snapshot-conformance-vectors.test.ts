import { expect, test } from "bun:test";
import vectors from "./snapshot-conformance.vectors.json";

test("shared byte vectors match Bun's independent SHA-256", () => {
  for (const row of vectors.files) expect(new Bun.CryptoHasher("sha256").update(row.text).digest("hex")).toBe(row.sha256);
});
