# 🩹 First Errors of `semio-framework-repo-remote-cache-staleness` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T07:01:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-cargo-request -p semio-framework-repo-profile -p semio-framework-repo-build-catalogue -p semio-framework-repo-remote-cache-staleness -p semio-framework-repo-remote-cache-status -p semio-framework-repo-fleet-sealed -p semio-framework-repo-fleet-http -p semio-framework-repo-fleet-tls -p semio-framework-repo-fleet-identity -p semio-framework-repo-remote-execution-status -p semio-framework-repo-fleet-output -p semio-framework-repo-fleet-readiness -p semio-framework-repo-capacity-command -p semio-framework-repo-disk-admission -p semio-repo-build-profile -p semio-framework-repo-sealed-status -p semio-framework-repo-consent-door -p semio-framework-repo-claim-command -p semio-framework-repo-build-reporting -p semio-framework-repo-bench-comparison -p semio-framework-repo-source-materialization -p semio-framework-repo-command-build -p semio-framework-repo-source-inventory -p semio-framework-repo-test-file-plan`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🏷️retention/🍂️staleness/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:109)

```text
error[E0499]: cannot borrow `next` as mutable more than once at a time
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🏷️retention/🍂️staleness/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:109:91
    |
109 | ... = files.iter().filter(|_| next() >= 0.1).map(|path| (path.clone(), json!(format!("v{}", (next() * 2.0) as usize)))).collect();
    |                           --- ----           --- ^^^^^^ second mutable borrow occurs here    ---- second borrow occurs due to use of `next` in closure
    |                           |   |              |
    |                           |   |              first borrow later used by call
    |                           |   first borrow occurs due to use of `next` in closure
    |                           first mutable borrow occurs here
```
