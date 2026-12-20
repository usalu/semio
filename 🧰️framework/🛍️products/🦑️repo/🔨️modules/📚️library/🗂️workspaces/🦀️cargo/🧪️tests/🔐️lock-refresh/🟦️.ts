/** 🔐️ Contract: a dependency edit names every workspace whose lock it makes stale and refreshes exactly those locks in one transaction, and a build selecting a workspace refreshes its lock before admission. The affected set is checked against real `cargo metadata` as third-party oracle.
 * @see ../../🔒️lock/🟦️.ts */
import { registeredToolExecutableV1 } from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { discoverCargoWorkspaces, refreshCargoLockBeforeAdmissionV1 } from "../../🟦️.ts";
import { cargoLockAffectedOwnersV1, refreshCargoLocksAfterDependencyEditV1 } from "../../🔒️lock/🟦️.ts";
import explicitSelection from "./explicit-selection.json" with {type:"json"};

const artifactRoot = process.env.SEMIO_TEST_ARTIFACT_DIR;
if (!artifactRoot) throw Error("SEMIO_TEST_ARTIFACT_DIR is required");
const crate = (name: string, dependencies = ""): string => `[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n${dependencies}`;
const workspace = (members: string, patterns: string, exclude = "[]", owners = ""): string => `[workspace]\nresolver="2"\nmembers=${members}\nexclude=${exclude}\n[workspace.metadata.semio.repository]\nschema-version=1\nexclude-patterns=[]\nmember-manifests=${patterns}\n${owners}`;
const files: Record<string, string> = {
  "Cargo.toml": workspace('["crates/a", "crates/b"]', '["crates/*/Cargo.toml"]', '["standalone", "other"]', 'owner-manifests=["standalone/Cargo.toml", "other/Cargo.toml"]\n'),
  "crates/a/Cargo.toml": crate("a"), "crates/a/lib.rs": "",
  "crates/b/Cargo.toml": crate("b"), "crates/b/lib.rs": "",
  "standalone/Cargo.toml": workspace('["lone"]', '["lone/Cargo.toml"]'),
  "standalone/lone/Cargo.toml": crate("lone", '[dependencies]\na={path="../../crates/a"}\n'), "standalone/lone/lib.rs": "",
  "other/Cargo.toml": workspace('["far"]', '["far/Cargo.toml"]'),
  "other/far/Cargo.toml": crate("far"), "other/far/lib.rs": "",
};
const build = (): string => {
  mkdirSync(artifactRoot, { recursive: true });
  const root = mkdtempSync(join(artifactRoot, "lock-refresh-"));
  for (const [path, text] of Object.entries(files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
  return root;
};
const control = { signal: new AbortController().signal } as never;
const oracle = (root: string, owner: string, name: string): boolean => {
  const run = Bun.spawnSync([registeredToolExecutableV1("cargo"), "metadata", "--offline", "--format-version", "1", "--manifest-path", join(root, owner, "Cargo.toml")], { cwd: root, env:{...process.env,RUSTC:"rustc",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:""}, stdout: "pipe", stderr: "pipe" });
  if (run.exitCode !== 0) throw Error(run.stderr.toString());
  return (JSON.parse(run.stdout.toString()).packages as { name: string }[]).some(row => row.name === name);
};

test("a dependency added to a crate affects exactly the workspaces that reach it, as real cargo resolves them", async () => {
  const root = build();
  writeFileSync(join(root, "crates/a/Cargo.toml"), crate("a", '[dependencies]\nb={path="../b"}\n'));
  const affected = cargoLockAffectedOwnersV1(root, ["crates/a/Cargo.toml"], discoverCargoWorkspaces(root)).map(owner => owner.manifest).sort();
  expect(affected).toEqual(["Cargo.toml", "standalone/Cargo.toml"]);
  const reaching = ["", "standalone", "other"].filter(owner => oracle(root, owner, "a")).map(owner => owner === "" ? "Cargo.toml" : owner + "/Cargo.toml");
  expect(affected).toEqual(reaching);
  expect(oracle(root, "standalone", "b")).toBe(true);
  expect(oracle(root, "other", "b")).toBe(false);
});

test("the dependency-edit transaction refreshes every affected lock and no other", async () => {
  const root = build(), seen: string[] = [];
  const refreshed = await refreshCargoLocksAfterDependencyEditV1(root, ["crates/a/Cargo.toml"], {}, control, { lock: async owner => { seen.push(owner.manifest); } });
  expect([...refreshed].sort()).toEqual(["Cargo.toml", "standalone/Cargo.toml"]);
  expect(seen).toEqual(refreshed as string[]);
  expect(await refreshCargoLocksAfterDependencyEditV1(root, ["other/far/Cargo.toml"], {}, control, { lock: async owner => { seen.push(owner.manifest); } })).toEqual(["other/Cargo.toml"]);
});

test("a build refreshes the lock of its selected workspace before admission, and queries and frozen lock commands refresh nothing", async () => {
  const root = build(), seen: string[] = [], ports = { lock: async (owner: { manifest: string }) => { seen.push(owner.manifest); } };
  expect(await refreshCargoLockBeforeAdmissionV1(root, ["build", "--manifest-path", join(root, "standalone/lone/Cargo.toml")], root, {}, control, ports)).toEqual(["standalone/Cargo.toml"]);
  expect(await refreshCargoLockBeforeAdmissionV1(root, ["metadata", "--no-deps", "--manifest-path", join(root, "Cargo.toml")], root, {}, control, ports)).toEqual([]);
  expect(await refreshCargoLockBeforeAdmissionV1(root, ["generate-lockfile", "--locked", "--offline", "--manifest-path", join(root, "Cargo.toml")], root, {}, control, ports)).toEqual([]);
  expect(seen).toEqual(["standalone/Cargo.toml"]);
});

test("an explicit manifest and named package refresh only that Cargo workspace",async()=>{
 const root=build(),seen:string[]=[],ports={lock:async(owner:{manifest:string})=>{seen.push(owner.manifest);}};
 expect(oracle(root,"","a")).toBe(true);expect(oracle(root,"","lone")).toBe(false);
 for(const row of explicitSelection.cases){seen.length=0;const args=row.args.map(arg=>arg.replace("{manifest}",join(root,"Cargo.toml")).replace("{member}",join(root,"standalone/lone/Cargo.toml"))),selected=[...await refreshCargoLockBeforeAdmissionV1(root,args,root,{},control,ports)].sort();expect(selected).toEqual(row.owners);expect([...seen].sort()).toEqual(row.owners);}
});

test("cargo resolves a path dependency with the invoking workspace lock alone", () => {
  const root = build();
  expect(oracle(root, "standalone", "a")).toBe(true);
  expect(existsSync(join(root, "standalone/Cargo.lock"))).toBe(true);
  expect(existsSync(join(root, "Cargo.lock"))).toBe(false);
});
