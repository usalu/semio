# Install preflight / Installations-Vorprüfung

`install-preflight.patch` (applies to the live tree, 0 rejects; not applied) adds `📚️library/🏗️build/🩺️preflight/🧾️install` and calls it in the release build before the source cut is taken.

It asks, with the repository's own functions and without compiling: what each sealed entry seals, walked by the installer's own source traversal (`censusNxAuthorizerSourcesV1` in one shared read session), and unresolved relative imports in those files; source and embedded boundaries of every crate in repo-cli's closure (default features, library, binaries and build script); absent workspace members; `cargo metadata --locked --offline`; the compiled operation catalogue.

Not covered: files that only features enabled by a dependent add, compiler-generated sources, and what Cargo's check of the lock finds after the metadata stage.

Test: `🧪️tests/🟦️.test.ts` (5 pass: python oracle for imports, boundaries and the sealed file list, which also equals the installer's capture; the installed Cargo for "the lock does not fit" and "a package is missing offline", each with its own sentence in both languages; needs a default or `RUSTUP_TOOLCHAIN` toolchain outside the workspace). On the live tree: 5,290 files (the count of the current seal receipts), about 30 s, about 1.8 GB peak; the earlier version followed only relative imports (1,014 files, 10 s, 0.9 GB) and missed 2,620 sealed modules. Run it with the install's `CARGO_HOME`, or Cargo reports missing packages.

Until the patch applies, `install-repo.sh check` runs the generated copy `../../install-preflight-check.ts` with `install-preflight-policy.json`. Delete both afterwards.

After applying: type check, and one real install to see the step run inside the release build (not run here).
