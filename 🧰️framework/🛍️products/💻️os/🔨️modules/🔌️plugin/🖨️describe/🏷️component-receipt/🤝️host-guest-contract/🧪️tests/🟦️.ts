/** 🤝️ The host-guest contract: the language-neutral vectors agree with the Python oracle, and both languages' texts come from the schema. */
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, test } from "bun:test";
import { orderedCargoProvenanceRowsV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { testPythonV1 } from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import vectors from "./🔣️.json" with { type: "json" };
import { HOST_GUEST_CONTRACT_RECORD_FILE, encodeHostGuestContractIdentityV1, hostGuestContractIdentityV1, hostGuestContractNoticeV1, hostGuestContractRowsIdentityV1, hostGuestContractRowsV1, hostGuestContractSubjectsV1, hostGuestContractTextV1, isHostGuestContractPathV1, parseHostGuestContractIdentityV1, readHostGuestContractIdentityV1 } from "../🟦️.ts";

const contract = schema.$defs.HostGuestContractV1.const;
const oracle = (): { paths: boolean[]; subjects: { count: number; paths: string[] }; identity: { base: string; edits: Record<string, string> } } => {
  const result = spawnSync(testPythonV1() ?? "python3", ["-I", fileURLToPath(new URL("./🐍️.py", import.meta.url))], { input: JSON.stringify({ contract, vectors }), encoding: "utf8" });
  if (result.status !== 0) throw new Error(result.stderr);
  return JSON.parse(result.stdout);
};

describe("HostGuestContractV1", () => {
  const python = oracle();

  test("the contract path predicate matches the vectors and the Python oracle", () => {
    expect(vectors.paths.map(row => isHostGuestContractPathV1(row.path))).toEqual(vectors.paths.map(row => row.contract));
    expect(python.paths).toEqual(vectors.paths.map(row => row.contract));
  });

  test("the subjects are the sorted, capped contract paths with their uncapped count", () => {
    expect(hostGuestContractSubjectsV1(vectors.subjects.input)).toEqual(vectors.subjects.expected);
    expect(python.subjects).toEqual(vectors.subjects.expected);
  });

  test("the incompatibility notice is written in the chosen language, and in both when none is chosen", () => {
    const path = vectors.subjects.expected.paths[0]!;
    const text = (language: "en" | "de") => contract.messages.incompatible[language].replace("{contractChangedCount}", "6").replace("{path}", path);
    expect(hostGuestContractTextV1(6, path, "en")).toBe(text("en"));
    expect(hostGuestContractNoticeV1(6, path, { SEMIO_LANGUAGE: "de" })).toBe(text("de"));
    expect(hostGuestContractNoticeV1(6, path, {})).toBe(`${text("en")} | ${text("de")}`);
  });

  const identityOf = async (edit: Record<string, string>) => {
    const root = mkdtempSync(join(tmpdir(), "hgc-"));
    try {
      for (const [path, text] of Object.entries({ ...vectors.identity.files, ...edit })) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
      return (await hostGuestContractIdentityV1(root)).digest;
    } finally { rmSync(root, { recursive: true, force: true }); }
  };

  test("the contract identity is the digest of the contract rows alone and matches the pinned vectors and the Python oracle", async () => {
    const expected = vectors.identity.expected;
    expect(await identityOf({})).toBe(expected.base);
    expect(python.identity.base).toBe(expected.base);
    for (const [name, edit] of Object.entries(vectors.identity.edits)) {
      expect(await identityOf(edit)).toBe(expected.edits[name as keyof typeof expected.edits]);
      expect(python.identity.edits[name]).toBe(expected.edits[name as keyof typeof expected.edits]);
    }
    expect(expected.edits.contract).not.toBe(expected.base);
    expect(expected.edits.added).not.toBe(expected.base);
    expect(expected.edits.outside).toBe(expected.base);
  });

  test("the identity of the rows read once equals the identity of the tree, so a host can judge the rows it read", async () => {
    const root = mkdtempSync(join(tmpdir(), "hgc-"));
    try {
      for (const [path, text] of Object.entries(vectors.identity.files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
      const rows = await hostGuestContractRowsV1(root);
      expect(rows.map(row => row[0])).toEqual(rows.map(row => row[0]).filter(isHostGuestContractPathV1));
      expect(rows).toEqual(orderedCargoProvenanceRowsV1(rows).rows);
      expect(rows.every(row => /^[0-9a-f]{64}$/u.test(row[1]))).toBe(true);
      expect(hostGuestContractRowsIdentityV1(rows)).toEqual(await hostGuestContractIdentityV1(root));
      expect(hostGuestContractRowsIdentityV1(rows).digest).toBe(vectors.identity.expected.base);
      await expect(hostGuestContractRowsV1(root, AbortSignal.abort())).rejects.toThrow();
    } finally { rmSync(root, { recursive: true, force: true }); }
  });

  test("a tree without contract sources has no identity", async () => {
    const root = mkdtempSync(join(tmpdir(), "hgc-"));
    try { await expect(hostGuestContractIdentityV1(root)).rejects.toThrow(); } finally { rmSync(root, { recursive: true, force: true }); }
  });

  test("the identity record is canonical, strict and readable beside an artifact", async () => {
    const identity = { schema: schema.$defs.HostGuestContractIdentityV1.const.schema, digest: vectors.identity.expected.base };
    const text = encodeHostGuestContractIdentityV1(identity);
    expect(text).toBe(`{"schema":"${identity.schema}","digest":"${identity.digest}"}\n`);
    expect(parseHostGuestContractIdentityV1(text)).toEqual(identity);
    for (const bad of [text.trimEnd(), text.replace(identity.digest, identity.digest.toUpperCase()), `{"digest":"${identity.digest}","schema":"${identity.schema}"}\n`, text.replace("v1", "v2"), "{}\n", "nope"]) expect(parseHostGuestContractIdentityV1(bad)).toBeUndefined();
    const root = mkdtempSync(join(tmpdir(), "hgc-"));
    try {
      expect(await readHostGuestContractIdentityV1(root)).toBeUndefined();
      writeFileSync(join(root, HOST_GUEST_CONTRACT_RECORD_FILE), text);
      expect(await readHostGuestContractIdentityV1(root)).toEqual(identity);
    } finally { rmSync(root, { recursive: true, force: true }); }
  });
});
