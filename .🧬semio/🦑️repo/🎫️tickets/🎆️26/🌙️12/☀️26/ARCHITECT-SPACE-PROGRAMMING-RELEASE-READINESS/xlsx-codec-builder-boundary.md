# XLSX codec and builder boundary

The base physical codec no longer has a normal dependency on the XLSX mutations package. The existing base assembly owns the original builder construction and derived builder facet; its public standards::v_ecma_376::subsets::base::io path continues to expose the builder, analyzer, composer, and physical codecs. The physical analyzer and leaf composer remain directly available from base-io, and its registry registers that composer. The original construction implementation is preserved in 🚪️io/derived-construction.rs.

The existing native-document suite, including builder ingestion, editor mutations and a Calamine round-trip comparison, is now explicitly mounted as an integration test on the assembly crate. Existing language-neutral native-document fixtures remain unchanged.

Governed XLSX cargo metadata --offline --locked --no-deps exited 0 (run 20261228T033402665Z-40351-2cuup8). The affected codec and assembly production units produced no limits findings. The pre-existing assembly library test unit remains over: 301,509 / 262,144 source bytes and 4,865 / 4,000 active lines; the relocated builder adds roughly 5 KB. The native-document suite is a separate integration unit.

No Rust compilation or test execution has passed for this change. At inspection the host reported −2,077 MB admission headroom, 14 active grants and 12 waiters. The full normal dependency tree is queued under repo admission. The Architect package and hub locks are owned by the coordinator and were not modified.

The workspace-only normal non-optional dependency traversal of that metadata receipt reaches neither XLSX mutations nor inferences; 26 external package owners were outside that no-deps receipt. The full governed Cargo tree waited for admission and was cancelled rather than adding pressure to the shared host.
