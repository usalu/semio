# Control plane progress · 6 December, 07:25 CET

## Verified since the last report

The new Rust Inputs executable passed the public English and German CLI journey and the official MCP SDK journey. The fixture checked 46 assertions in 57.48 seconds. The worker accepts escaped JSON header strings while authenticating the exact bytes of the graph. Sixteen alternating development-worker runs returned identical documents. Median elapsed time was 1,046.84 ms before and 988.68 ms after. The optimized build is an earlier source capture and has its own pending measurement. [Inputs results](resident-request-json-qualification.md)

Bazel now has a native Rust verification path. It passed against the installed Bazel 8.4.2 in both languages, and the controlled fixture verified executable selection and cancellation. The three Cargo-installed tools also passed real installed verification and managed executable precedence. Native verification for wasm-opt is underway. [Bazel verification](native-bazel-version-verification.md) · [Cargo-installed tool verification](native-cargo-installed-version-verification.md)

On ARM64 Linux, the public Test File command and MCP reattachment worked in English and German through the release Repo executable and standalone dashboard. Windows ConPTY remains unverified. The enrolled Windows machine has reported workspace preparation activity. [Linux qualification](dashboard-entry-release-qualification.md) · [Windows availability](dashboard-native-windows-verification.md)

The fleet admission typecheck exposed four Land integration errors. The repaired baseline contract distinguishes failures caused by a change from an incomplete baseline and preserves a hard failure when a timeout cannot be attributed. The targeted Land tests passed 58 cases. The original scoped fleet typecheck then passed on the repaired sources. The separate full product typecheck was killed with exit 137. [Land tests](land-baseline-verdict-integration.md) · [Fleet typecheck rerun](🗑️generated/routes/ts-operation-admission-repaired.log)

## Search and inventory

Sampling the current Rust search executable at about four and twenty seconds put every main-thread sample in filesystem inventory acquisition. The process had reached 269.4 MiB at the later sample. These observations direct the performance work toward walking the repository. Whole-checkout searches on the installed release were interrupted after more than three minutes and yielded no completed response. [Search audit](native-search-query-audit.md)

The Rust inventory used lossy string conversion for native filenames. On Linux, distinct byte names can then refer to the same Unicode path in the agent-facing inventory. The walk now emits only losslessly addressable names, and scoped lookup compares the physical directory entry to the exact requested component. Six physical filenames and five scopes passed in an ARM64 Linux guest, including a valid replacement character next to a distinct invalid byte name. An independent TextDecoder reference passed the same five scopes. The expanded law also passed directory-only and ordinary enumeration on an ARM64 Linux rebuild (binary b1027a6d8998). [Linux test output](🗑️generated/routes/linux-inventory-native-names.serial)

## Work still in progress

The optimized release has emitted more than 380 Cargo artifacts. Final linking, source-bound publication and public measurements are still pending. A live named request to g1-m15 timed out after 60 seconds during upload. Worker execution did not start. A successful execution receipt and proof of the new scheduler policy are separate outstanding checks. The updated worker and scheduler agree in local tests. The deployed load rows have not yet exposed the new availability observation. [Release run](🗑️generated/routes/current-resident-release-0701.log) · [Fleet admission and rollout](named-profile-fleet-load-admission.md)
