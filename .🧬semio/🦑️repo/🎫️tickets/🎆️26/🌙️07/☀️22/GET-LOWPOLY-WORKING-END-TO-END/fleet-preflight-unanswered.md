# Fleet preflight unanswered import

The g1-m18 frozen native preflight reported E0432 for super::readiness::unanswered. Current live source contains the function: 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📐️observation/🦀️.rs:258 declares pub fn unanswered(name: &str, now: u64) -> Worker. Its Cargo manifest at the sibling 📦️packages/🦀️rust/Cargo.toml names semio-framework-repo-fleet-readiness and points lib.path directly to that file.

The importer is the sibling 🚦️ready/🩺️workers/🦀️.rs:3, built as workers by 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📊️fleet/🦀️.rs, which reexports that readiness crate as readiness. These live declarations line up. The frozen worker error is evidence about its admitted source and compiled dependencies at that time, not evidence that the present live function is absent. The available local evidence cannot distinguish a different frozen cut, stale dependency artifact, or another worker-side cause; no remote contents were inspected.

A focused behavioral test already exists as semio_framework_repo_dashboard_fleet::workers::tests::slow_origins_overlap_and_a_hanging_origin_holds_back_no_row, with language-neutral slow-origins vectors; a genuine managed crate test would also typecheck the import. No native build or test was started, and no source was changed.
