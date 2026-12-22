import { closedWorkspaceSourceV1 } from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🕸️planning/🟦️.ts";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import projection from "./🧫️projection.json" with { type: "json" };
import projectionSchema from "./🧬️projection.schema.json" with { type: "json" };
import { validateCargoProjectedSourceV1 } from "../../🟦️.ts";
import oracle from "./🧫️invocation-provenance.json" with { type: "json" };
import { expect, it } from "bun:test";
import { announcedUnitIdentityV1, componentProvenanceFromClosureV1, invocationProvenanceLeavesV1 } from "../🟦️.ts";
import { componentSourcesV1 } from "../../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { componentProvenanceDigestsV1 } from "../../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts";

it("binds selected invocation inputs without another package and agrees with narrow provenance", () => {
  const roots = { repository: "/repo", build: "/repo/build", cargoHome: "/home/user/.cargo", home: "/home/user" }, target = "wasm32";
  const unit = (name: string) => ({ message: { package_id: name, target: { name, kind: ["lib"] }, manifest_path: `/repo/${name}/Cargo.toml`, filenames: [] }, observedAtMs: 1, depInfo: [], inputs: [{ path: `/repo/${name}/src/lib.rs`, kind: "file" as const, sha256: "1".repeat(64) }], artifacts: [] });
  const a = unit("a"), b = unit("b"), invocationInputs = [{ path: "/repo/Cargo.toml", sha256: "2".repeat(64) }, { path: "/repo/a/Cargo.toml", sha256: "3".repeat(64) }, { path: "/repo/b/Cargo.toml", sha256: "4".repeat(64) }, { path: "/repo/a/.cargo/config.toml", sha256: null }];
  const staged = { receiptPath: "/receipt", manifest: "/repo/Cargo.toml", cwd: "/repo", args: [], invocationInputs, units: [a, b], buildResources: [] }, { leaves, sources } = invocationProvenanceLeavesV1(staged, target, roots), closure = new Set([announcedUnitIdentityV1(a.message, target)]);
  const digest = (value: typeof staged) => componentProvenanceFromClosureV1(closure, leaves, sources, { staged: value, target, roots });
  const result = digest(staged), narrow = componentProvenanceDigestsV1({ ...staged, units: [a] }, roots);
  expect({ sourceTreeDigest: result.sourceTreeDigest, provenanceSha256: result.root }).toEqual(narrow);
  expect(narrow).toEqual(oracle);
  expect(componentSourcesV1(result.sources).sourceTreeDigest).toBe(result.sourceTreeDigest);
  expect(result.sources).toContainEqual(["a/.cargo/config.toml", null]);
  expect(digest({ ...staged, invocationInputs: invocationInputs.map((row) => row.path === "/repo/b/Cargo.toml" ? { ...row, sha256: "5".repeat(64) } : row) })).toEqual(result);
  expect(digest({ ...staged, invocationInputs: invocationInputs.map((row) => row.path === "/repo/a/.cargo/config.toml" ? { ...row, sha256: "6".repeat(64) } : row) }).root).not.toBe(result.root);
});

it("keeps Cargo home evidence external even when Cargo home is inside the checkout", () => {
  const roots = { repository: "/repo", build: "/repo/build", cargoHome: "/repo/store/cargo", home: "/home/user" };
  const observed = { manifest: "/repo/Cargo.toml", cwd: "/repo", args: [], units: [{ message: { manifest_path: "/repo/a/Cargo.toml" }, inputs: [{ path: "/repo/a/lib.rs", kind: "file" as const, sha256: "1".repeat(64) }], artifacts: [] }], buildResources: [], invocationInputs: [{ path: "/repo/store/cargo/config.toml", sha256: null }] };
  const first = componentProvenanceDigestsV1(observed, roots), second = componentProvenanceDigestsV1({ ...observed, invocationInputs: [{ ...observed.invocationInputs[0]!, sha256: "2".repeat(64) }] }, roots);
  expect(first.sourceTreeDigest).toBe(second.sourceTreeDigest);
  expect(first.provenanceSha256).not.toBe(second.provenanceSha256);
});

it("binds the exact alternate resolver lock even outside unit ancestors", () => {
  const roots = { repository: "/repo", build: "/repo/build", cargoHome: "/cargo" }, lock = "/repo/build/locked/Cargo.lock";
  const observed = { manifest: "/repo/Cargo.toml", cwd: "/repo", args: ["--config", `resolver.lockfile-path=${JSON.stringify(lock)}`], units: [{ message: { manifest_path: "/repo/a/Cargo.toml" }, inputs: [{ path: "/repo/a/lib.rs", kind: "file" as const, sha256: "1".repeat(64) }], artifacts: [] }], buildResources: [], invocationInputs: [{ path: lock, sha256: "2".repeat(64) }] };
  const first = componentProvenanceDigestsV1(observed, roots), second = componentProvenanceDigestsV1({ ...observed, invocationInputs: [{ path: lock, sha256: "3".repeat(64) }] }, roots);
  expect(first.sourceTreeDigest).toBe(second.sourceTreeDigest);
  expect(first.provenanceSha256).not.toBe(second.provenanceSha256);
});


it("rejects conflicting mapped source bytes instead of hiding one observation", () => {
  const roots = { repository: "/repo", build: "/repo/build", cargoHome: "/cargo" }, target = "wasm32";
  const unit = { message: { package_id: "a", target: { name: "a", kind: ["lib"] }, manifest_path: "/repo/a/Cargo.toml", filenames: [] }, observedAtMs: 1, depInfo: [], inputs: [{ path: "/repo/a/lib.rs", kind: "file" as const, sha256: "1".repeat(64) }, { path: "/repo/a/lib.rs", kind: "file" as const, sha256: "2".repeat(64) }], artifacts: [] };
  const { leaves, sources } = invocationProvenanceLeavesV1({ units: [unit], buildResources: [] }, target, roots);
  expect(() => componentProvenanceFromClosureV1(new Set([announcedUnitIdentityV1(unit.message, target)]), leaves, sources)).toThrow();
});


it("requires the observed projected bytes to equal the authored counterpart", () => {
  expect(new Ajv({ strict: true }).validate(projectionSchema, projection)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of projection.cases) {
      const oracle = db.query("select ? is not null and ? = ? as accepted").get(row.authored, row.projected, row.authored) as { accepted: number };
      const validate = () => validateCargoProjectedSourceV1({ path: "/mirror/lib.rs", kind: "file", sha256: row.projected }, { path: "/repo/lib.rs", kind: row.authored ? "file" : "missing", sha256: row.authored });
      if (oracle.accepted) expect(validate).not.toThrow(); else expect(validate).toThrow();
    }
  } finally { db.close(); }
});


it("normalizes only witnessed source rows while retaining the raw compiler leaf", () => {
  const roots = { repository: "/repo", build: "/repo/build", cargoHome: "/cargo" }, target = "wasm32", projected = "/repo/.cache/w/closure/a/lib.rs", original = "/repo/a/lib.rs";
  const unit = { message: { package_id: "a", target: { name: "a", kind: ["lib"] }, manifest_path: "/repo/a/Cargo.toml", filenames: [] }, observedAtMs: 1, depInfo: [], inputs: [{ path: projected, kind: "file" as const, sha256: projection.cases[0]!.projected }], artifacts: [] };
  const observed = { units: [unit], buildResources: [] }, raw = invocationProvenanceLeavesV1(observed, target, roots), witnessed = invocationProvenanceLeavesV1({ ...observed, sourcePaths: new Map([[projected, original]]) }, target, roots), id = announcedUnitIdentityV1(unit.message, target);
  expect(witnessed.leaves.get(id)).toBe(raw.leaves.get(id));
  expect(witnessed.sources.get(id)).toEqual([["a/lib.rs", projection.cases[0]!.projected]]);
  expect(raw.sources.get(id)).toEqual([[".cache/w/closure/a/lib.rs", projection.cases[0]!.projected]]);
});


it("maps only issued mirror entries and refuses generated files", () => {
  const answer = { generated: "/repo/.cache/w/closure", workspace: { root: "/repo", workspace: "nested", chain: [["nested", "shared"], ["crate", "Cargo.toml", "Cargo.lock"]] } } as unknown as Parameters<typeof closedWorkspaceSourceV1>[0];
  expect(closedWorkspaceSourceV1(answer, "/repo/.cache/w/closure/nested/crate/lib.rs")).toBe("/repo/nested/crate/lib.rs");
  expect(closedWorkspaceSourceV1(answer, "/repo/.cache/w/closure/shared/lib.rs")).toBe("/repo/shared/lib.rs");
  expect(closedWorkspaceSourceV1(answer, "/repo/lib.rs")).toBeUndefined();
  expect(() => closedWorkspaceSourceV1(answer, "/repo/.cache/w/closure/nested/Cargo.toml")).toThrow();
  expect(() => closedWorkspaceSourceV1(answer, "/repo/.cache/w/closure/.semio-mirror.json")).toThrow();
  expect(() => closedWorkspaceSourceV1(answer, "/repo/.cache/w/closure/unissued/lib.rs")).toThrow();
});
