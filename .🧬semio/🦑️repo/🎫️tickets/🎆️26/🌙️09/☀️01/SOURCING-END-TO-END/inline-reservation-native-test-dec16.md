# Inline Reservation Native Test — 16 December

The supported exact owner is:

```text
repo test-rust --language=en semio_plugin_tests_14_2::plugin_builder_contract_tests_4::inline_interactions_release_reservations_before_next_shell_note
```

The test-rust selector was exercised read-only with the actual companion package identity (repo run `20261216T060910888Z-97167-ffsw12`): it chooses the root workspace package `semio-plugin-tests-14-2`, its library, and the exact filter `plugin_builder_contract_tests_4::inline_interactions_release_reservations_before_next_shell_note`. It delegates to `repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-tests-14-2 --lib --no-fail-fast -- <filter> --exact`. The exact public test-rust command verifies that the named test actually ran; Cargo artifacts are reusable only through the normal owner.

The schema-owned `test-rust` scheduler estimate is 1,024 MB minimum and 1,536 MB limit, and its Cargo child books its own admission. This exceeds the present 512 MB ceiling before compilation. A read-only native cache inventory found no matching `semio_plugin_tests_14_2-*` binary in the currently mounted Rust unit cache or native target/build/published/component trees. The test crate has 59 dev dependencies; the existing wasm Hub build does not establish a warm native test executable. No estimate that compilation will fit in 512 MB or finish quickly is supported.

The real fixture mounts an app with the original caller and identity, performs the JSON-declared 70 inline interactions, checks each exact slot release, awaits the next shell note, checks final slot/permit/index emptiness, and retires the caller. A standalone isolated predicate harness does not exercise that contract.

The live worktree and retained source cuts `f4f58118d054`, `7dae966e0863`, and `b06c17e0c480` match byte-for-byte for the mounted test source (`52226b20182a98c3` SHA-256 prefix) and its reserved-route production owner (`bd991be63b5ba446`); this is not a full closure comparison. The public test-rust Cargo child explicitly strips inherited private snapshot variables, so it opens fresh caller custody; it does not adopt the running Hub's retained cut or its live compiler lease. Use the normal owner after the competing Hub/browser load has released enough governed capacity and the relevant source closure is stable. A new successful run proves the then-current owned source, not automatically the previously retained Hub cut; exact-cut equivalence requires the owner's complete provenance check.

Capacity snapshot during this audit reported 9 running and 2 waiting, with 573 MB spare and a recent native unit peak above 2 GB. No test, build, process intervention, or product change was started in this audit.

## Fleet file route

`repo fleet run --on=any test-file --json -- '<fixture path>'` is a declared, tested operation. A local `repo test-file --dry-run --json --language=en -- <fixture path>` mapped the actual included `🖱️interaction-hover-and-select-laws/🦀️.rs` to package `semio-plugin-tests-14-2`, `--lib` (local dry-run output). The generated Cargo arguments contain no function filter: this executes the entire companion library, not the single exact case. Its aggregate file receipt is not itself proof of the named test result; check actual output/receipt and source proof. The named `test-rust` route is narrower. There are currently no ready fleet workers, and no remote action was dispatched. After Hub/browser work releases capacity, use the exact local command above with normal scheduler admission and a stable source closure; it verifies the named test actually ran.

## Local exact attempt

Run `20261216T071036626Z-81669-3mg6kf` selected one test in `semio-plugin-tests-14-2 --lib`, regenerated its owned prerequisites and entered the native dependency compile. The Cargo child admitted 2,848 MB of its 3,125 MB request. Its managed dynamic jobserver increased the initial single token as ordinary CPU admission permitted. The separate active Hub then requested +3,203 MB for `semio_s_artifact_stdio_pdf_model_graphics` while the host projected only 97 MB spare. The exact supplemental Cargo process group received SIGINT on `20261216T072045435Z-4807-em3fzu` to return its reservation for Hub. It exited before the fixture supplied a verdict. Full owner and grant cleanup was verified in `20261216T072100498Z-5234-yn7ape`, and projected headroom increased to 2,948 MB. Warm dependency work stays under its ordinary cache owner. The earlier real browser proof and language-neutral SQLite oracle remain the completed reservation evidence.
