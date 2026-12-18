/** ⚠️ Plugin-crate and target scope for `verify rust-warnings`.
 * @see 📜️script.ts
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { GlobV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";
import { runtimeParseTomlV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import { refuseVerifyV1, sayVerifyV1 } from "../📖️texts/🟦️.ts";

/** 🦀️ Shipping plugins, extensions, and their artifact libraries from the repository's package catalog. */
function pluginCrateNames(root: string, includeSupport = false): string[] {
  const workspace = (runtimeParseTomlV1(readFileSync(join(root, "Cargo.toml"), "utf8")) as { workspace: { members: string[]; exclude?: string[] } }).workspace;
  const excluded = (workspace.exclude ?? []).map((pattern) => new GlobV1(pattern));
  const manifests = workspace.members.flatMap((member) => {
    const paths = [...new GlobV1(`${member}/Cargo.toml`).scanSync({ cwd: root, onlyFiles: true })];
    if (!paths.length) throw refuseVerifyV1("missing","rust-warnings.member-manifest-missing-for",{member:String(member)});
    return paths.filter((path) => !excluded.some((pattern) => pattern.match(path.slice(0, -"/Cargo.toml".length))));
  });
  const names = manifests.flatMap((path) => {
    const manifest = runtimeParseTomlV1(readFileSync(join(root, path), "utf8"));
    const pkg = (manifest as { package?: { name?: string; metadata?: { semio?: { role?: string } } } }).package;
    const name = pkg?.name;
    if (!name) throw refuseVerifyV1("missing","rust-warnings.package-name-missing-in",{path:String(path)});
    return ["plugin", "extension"].includes(pkg?.metadata?.semio?.role ?? "") || name.startsWith("semio-s-artifact-") || name.startsWith("semio-framework-artifact-") || (includeSupport && name.startsWith("semio-s-plugin-")) ? [name] : [];
  });
  return [...new Set(names)].sort();
}

/** 🎯️ Native test surfaces, WASI component libraries, and browser actor/renderer libraries; with `explicit` crates the member scan of the repository is not made at all, so a member Cargo cannot load does not stop a run for other crates. */
export function rustWarningTargetScope(root: string, target: string | undefined, explicit: readonly string[] = []): { packages: string[]; scopeArgs: string[]; targetArgs: string[]; packageArgs: Record<string, string[]> } {
  const renderer = "semio-renderer-wgpu";
  const named = (all: () => string[]): string[] => (explicit.length ? [...new Set(explicit)] : all());
  if (target === "wasm32-wasip2") return { packages: named(() => pluginCrateNames(root)), scopeArgs: ["--lib"], targetArgs: ["--target", target], packageArgs: {} };
  if (target === "wasm32-unknown-unknown") return { packages: named(() => ["semio-framework-actor", renderer]), scopeArgs: ["--lib"], targetArgs: ["--target", target], packageArgs: {} };
  if (target && target !== "native") throw refuseVerifyV1("invalid","rust-warnings.unknown-target",{target:String(target)});
  return { packages: named(() => ["semio-framework-actor", "semio-framework", "semio-os-kernel", renderer, ...pluginCrateNames(root, true)]), scopeArgs: ["--all-targets"], targetArgs: [], packageArgs: { [renderer]: ["--features", "native-bin"], "semio-os-kernel": ["--features", "native-bin"] } };
}

/** 🧪️ Validates language-neutral target vectors and independently compares shipping coverage with Cargo metadata. */
export function rustWarningScopeChecks(root: string): number {
  const fixture = JSON.parse(readFileSync(join(root, "🧪️tests/🧫️fixtures/🦀️rust-warnings/🔣️.json"), "utf8")) as {
    cases: { target: string; requiredPackages: string[]; scopeArgs: string[]; targetArgs: string[]; rendererFeatures: string[] }[];
    rejectedTargets: string[];
  };
  for (const row of fixture.cases) {
    const scope = rustWarningTargetScope(root, row.target);
    for (const pkg of row.requiredPackages) if (!scope.packages.includes(pkg)) throw refuseVerifyV1("failed","rust-warnings.verify-rust-warnings-misses",{target:String(row.target),pkg:String(pkg)});
    for (const [actual, expected] of [[scope.scopeArgs, row.scopeArgs], [scope.targetArgs, row.targetArgs], [scope.packageArgs["semio-renderer-wgpu"] ?? [], row.rendererFeatures]]) {
      if (JSON.stringify(actual) !== JSON.stringify(expected)) throw refuseVerifyV1("invalid","rust-warnings.verify-rust-warnings-target-arguments-differ-for",{target:String(row.target)});
    }
    if (new Set(scope.packages).size !== scope.packages.length) throw refuseVerifyV1("invalid","rust-warnings.verify-rust-warnings-duplicate-package-in",{target:String(row.target)});
  }
  for (const target of fixture.rejectedTargets) {
    let rejected = false;
    try { rustWarningTargetScope(root, target); } catch { rejected = true; }
    if (!rejected) throw refuseVerifyV1("invalid","rust-warnings.verify-rust-warnings-unsupported-target-was-accepted",{target:String(target)});
  }
  const cargo = Bun.spawnSync(["cargo", "metadata", "--locked", "--no-deps", "--format-version=1"], { cwd: root });
  if (cargo.exitCode !== 0) throw refuseVerifyV1("failed","rust-warnings.verify-rust-warnings-cargo-metadata-failed",{stderr:cargo.stderr.toString()});
  const metadata = JSON.parse(cargo.stdout.toString()) as { packages: { name: string; metadata?: { semio?: { role?: string } } | null }[] };
  const oracle = metadata.packages.filter((pkg) => ["plugin", "extension"].includes(pkg.metadata?.semio?.role ?? "") || (pkg.name.startsWith("semio-s-artifact-") || pkg.name.startsWith("semio-framework-artifact-"))).map((pkg) => pkg.name).sort();
  const components = rustWarningTargetScope(root, "wasm32-wasip2").packages;
  if (JSON.stringify(components) !== JSON.stringify(oracle)) throw refuseVerifyV1("invalid","rust-warnings.verify-rust-warnings-repository-discovery-differs-from");
  sayVerifyV1("rust-warnings.verify-rust-warnings-target-vectors-rejection-vectors",{count:fixture.cases.length,count2:fixture.rejectedTargets.length,count3:oracle.length});
  return fixture.cases.length + fixture.rejectedTargets.length + 1;
}
