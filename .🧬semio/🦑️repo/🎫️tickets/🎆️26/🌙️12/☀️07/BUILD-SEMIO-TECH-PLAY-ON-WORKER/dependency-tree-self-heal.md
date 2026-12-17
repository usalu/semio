# Dependency tree self-heal

## Finding
- `repo dependencies ensure` runs through the sealed front door (`🚪️door/📜️script.ts` -> sealed trampoline). Its closure imports installed packages (`typescript`, `@iarna/toml`), so with a vanished tree it died before it could install.
- Managed layout: `node_modules` and each workspace `node_modules` are links into `.cache/b/d/m/j/<scope-hash>/{node_modules,w/<n>/node_modules}`. Deleting the image left dangling links.
- `dependency-stamp.v1.json` was trusted without looking at the tree (`observeDependencyStampV1` only hashed sources).
- Bun auto-install hid missing packages; already fixed by `[install] auto = "disable"` in `bunfig.toml`.

## Design (implemented)
Module `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/` (node: builtins only, `🟨️.mjs` + `.d.mts`, data `🔣️.json`, schema, fixture test).
1. `inspectDependencyTreeV1(root)` compares reality: every managed link target exists and stays inside `.cache/b/d/m/j`; key packages (`typescript`, `@iarna/toml`) are installed at the version `bun.lock` locks. Result `ok | cold | damaged`. Cold (no tree/lockfile) is left to the bootstrap.
2. `healDependencyTreeV1(root)` runs as the first statement of the door script, before any import of installed code, so every `repo ...` command heals first:
   - cross-process lock (`.cache/b/c/dependency-heal.lock`, pid liveness, bounded wait); peers re-inspect and skip;
   - recreates missing link targets (foreign links outside the link root are reported and never touched);
   - installs with the process's pinned Bun using the arguments of the bun manager's own `sync` operation (`--frozen-lockfile`, `--ignore-scripts` from `recipe.lifecycle`, backend per platform), so lifecycle handling equals the normal ensure path; one source, no duplicated flags;
   - progress every 10 s on stderr, SIGINT/SIGTERM cancel and end the install process tree (exit 130);
   - voids both stamps, then proves the result by inspecting again.
3. The stamp is never trusted alone: `observeDependencyStampV1` returns nothing when the inspection says `damaged`, so the complete verification decides.
4. Texts: en + de (both when no language is chosen). Bypass: `SEMIO_DEPENDENCIES_HEAL=off`.

## Test
`.../🧯️dependency-heal/🧪️tests/🟦️.ts` with language-agnostic `🔣️.json` (small lockfile, temp worktree, scenarios vanished, version drift, intact, cold, foreign link; failure, cancellation, bypass, schema and en/de coverage). The installer is a port; no network.

## Update: every scope, oracle, laws
- Scopes: the root plus every directory (depth 2) with its own `package.json` and `bun.lock` and an existing `node_modules` link. One repair pass recreates all missing targets, then installs each damaged scope once (root first, cwd = scope). `dependencyHealPlanV1` names them.
- Split for the startup byte budget: `🟨️.mjs` (inspect + plan, always loaded) and `🩹️repair/🟨️.mjs` (lock, install, texts; loaded only when damaged).
- Third-party oracle: `🧪️tests/🐍️.py` re-implements inspection and the plan independently; the TS test compares status, target and foreign counts, package states and plan on every fixture scenario (vanished, version drift, other scope vanished, intact, cold, foreign link).
- Fixed a stale stamp-test fixture (missing launcher registry file in its temp workspace).

## Laws (serial)
- heal fixture + oracle: 10/10, run 20261215T190458764Z-31348-3koafm
- stamp: 12/12, run 20261215T190523814Z-32009-b2tin3
- door startup: 1 fail "help bytes 125433 > 125000", run 20261215T190539214Z-32394-kwoe0f; the number is identical before and after the heal split and the test drives `🏃️direct/📜️driver.ts`, so it is not caused by this change (peer growth of the help closure).
- sealed closure: run 20261215T190602217Z-32810-6vj8ky exit 78 "Unexpected }", caused by a peer's in-flight syntax error in `🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts`; rerun when it is fixed.

## Limits
- No Go-launcher pre-step; the door hook covers all build routes.
- Scopes deeper than `scopeDepth` (2) are left to `dependencies sync --all`.

## Partition open and legacy births (live findings)

- The heal opens the dependency partition inside `receiveOrOpenScriptProcessInvocationV1` and `withRepositoryRuntimeEntriesV1`. The latter supplies the captured runtime entry provider that the fixed backend's allocate/activate child needs (`original-captured-runtime-entry-provider-required` otherwise).
- `IncompleteBirthRetention` declares `sidecars: ["boot-recovery"]`. An anchorless, inactive partition holding only `m` plus the boot-recovery ledger is retained whole into `birth-<id>` and born fresh. No migration code.
- Live proof (all `.cache/b` partitions moved aside): d, l, o, g, n, t, p, s, r born. `repo leases status` exits 0. The heal reinstalled all six scopes.
- Open: `repo dependencies ensure` then fails with `Directory partition capacity exceeded` (fault c420ba58). The `diagnostics` partition `o` is born with 908 MiB although the policy declares 2 GiB. Its source is not yet traced.
- Fixture tests could not be re-run: peers' in-flight edits block promotion and the suite table.
