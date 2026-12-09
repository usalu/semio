mod tests {
    use super::*;
    use semio_s_artifact_stdio_semio_audio_model::schema::snapshot::SemioAudioFormat;
    use semio_s_artifact_stdio_semio_audio_model::schema::snapshot::SemioAudioSnapshot;

    /// 🧪️ A clean, valid audio snapshot delegates to `SemioAudioValidator` and reports no hard
    /// (error-severity) diagnostics.
    #[semio_framework_async_macros::async_test]
    async fn clean_audio_snapshot_delegates_and_reports_no_errors() {
        let snapshot = SemioSnapshot { subset: SemioSubsetSnapshot::Audio(SemioAudioSnapshot { sample_rate: 44_100, format: SemioAudioFormat::Pcm16, ..Default::default() }), ..Default::default() };
        let bytes = <SemioSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snapshot);
        let diagnostics = SemioValidator::validate(&IoPayload::Binary(bytes)).await;
        assert!(diagnostics.iter().all(|d| d.severity != semio_framework_diagnostic::Severity::Error), "clean snapshot must not report hard errors: {diagnostics:?}");
    }

    /// 🧪️ An invalid audio snapshot (`sample_rate == 0`, a real invariant `SemioAudioValidator`
    /// checks per `subsets::audio::composer`'s own doc comment) delegates through and the
    /// underlying subset's real diagnostic surfaces unchanged.
    #[semio_framework_async_macros::async_test]
    async fn invalid_audio_snapshot_surfaces_the_delegated_subsets_own_diagnostic() {
        let snapshot = SemioSnapshot { subset: SemioSubsetSnapshot::Audio(SemioAudioSnapshot { sample_rate: 0, format: SemioAudioFormat::Pcm16, ..Default::default() }), ..Default::default() };
        let bytes = <SemioSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snapshot);
        let diagnostics = SemioValidator::validate(&IoPayload::Binary(bytes)).await;
        assert!(!diagnostics.is_empty(), "zero sample_rate must be flagged");
    }

    /// 🧪️ A payload that doesn't decode as a `SemioSnapshot` at all degrades to the documented
    /// soft warning, never a panic.
    #[semio_framework_async_macros::async_test]
    async fn undecodable_payload_returns_soft_warning_not_panic() {
        let diagnostics = SemioValidator::validate(&IoPayload::Binary(vec![0xff, 0x00, 0x01])).await;
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].severity, semio_framework_diagnostic::Severity::Warning);
    }

    //#region 🔖️ConformanceLaws
    /// 🧪️ Per-artifact conformance laws (grammar recipe §4 item 8) for `s.stdio.semio`'s (the
    /// `✉️base` envelope union) three facets — following `flow`'s/`value`'s own established
    /// pilot pattern. Lives in this composer's own test region: `any` has no per-standard
    /// `⚙️engine` dir the way json/csv/zip/png do, and v1's SHARED
    /// `🏅️standards/🔖️v1/⚙️engine/🦀️.rs` only aggregates all 14 subsets' `register()`
    /// calls (no test module of its own, and out of this ticket's `✉️base/`-only edit scope anyway).
    mod conformance_laws {

        use crate::schema::{diff, mutations, snapshot};
        use protocol::{DiffBinary,DiffText, OpBinary, OpText};

        /// ✅️ "committed files parse": all 6 handcrafted `.grammar.semio`/`.protocol.semio` files
        /// parse under the real dialect — independent of, and cheaper than, the two `recognize`/
        /// `walk_protocol` laws below.
        #[semio_framework_async_macros::async_test]
        async fn committed_facet_files_parse() {
            for (label, text) in [("snapshot grammar", crate::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO), ("mutations grammar", crate::io::text::mutations::COMPONENT_GRAMMAR_SEMIO), ("diff grammar", crate::io::text::diff::COMPONENT_GRAMMAR_SEMIO)] {
                let grammar = semio_framework_dsl::parse_grammar(text).unwrap_or_else(|e| panic!("{label}: parse_grammar failed: {e:?}"));
                assert_eq!(grammar.dialect, semio_framework_dsl::SemioDialect::Grammar, "{label}: expected grammar dialect");
            }
            for (label, text) in [("snapshot protocol", crate::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO), ("mutations protocol", crate::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO), ("diff protocol", crate::io::binary::diff::COMPONENT_PROTOCOL_SEMIO)] {
                semio_framework_dsl::parse_protocol(text).unwrap_or_else(|e| panic!("{label}: parse_protocol failed: {e:?}"));
            }
        }

        /// ✅️ `grammar_conformance_law`: the snapshot grammar recognizes real `print_dsl` output
        /// for the demo snapshot — same preamble-stripped body reconstruction the eventual
        /// `m5_handcrafted_grammar_conformance` harness uses (envelope id prepended as the bare
        /// `artifact-mark` token), so this is a direct proof this facet will pass that harness
        /// once graduated.
        #[semio_framework_async_macros::async_test]
        async fn grammar_conformance_law() {
            let grammar = semio_framework_dsl::parse_grammar(crate::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO).expect("parse snapshot grammar");
            let recognizer = semio_framework_dsl::Recognizer::compile(&grammar, &semio_os_kernel::os_dsl::grammar::family_fragments().expect("OS family grammar"), semio_os_kernel::os_dsl::grammar::product_macros()).expect("selected grammar fragments");
            let text = pack::snapshot::ArtifactDsl::print_dsl(&snapshot::demo_semio_snapshot());
            let (envelope, body) = store::semio_format::split_text_preamble(&text).expect("split preamble");
            let reconstructed = format!("{}\n{body}", envelope.envelope_id());
            assert!(recognizer.recognize(&reconstructed).expect("recognize"), "grammar did not recognize demo dsl body:\n{reconstructed}");
        }

        /// ✅️ `ops_grammar_conformance_law`: the mutations grammar recognizes real `print_op`
        /// output for every `SemioMutation` case (`mutations::demo_mutation_cases()`) — all 15
        /// top-level tags, incl. all 13 wrapped subset kinds.
        #[semio_framework_async_macros::async_test]
        async fn ops_grammar_conformance_law() {
            let grammar = semio_framework_dsl::parse_grammar(crate::io::text::mutations::COMPONENT_GRAMMAR_SEMIO).expect("parse mutations grammar");
            let recognizer = semio_framework_dsl::Recognizer::compile(&grammar, &semio_os_kernel::os_dsl::grammar::family_fragments().expect("OS family grammar"), semio_os_kernel::os_dsl::grammar::product_macros()).expect("selected grammar fragments");
            for mutation in mutations::demo_mutation_cases() {
                let printed = mutation.print_op();
                assert!(recognizer.recognize(&printed).unwrap_or(false), "mutations grammar did not recognize {printed:?} (from {mutation:?})");
            }
        }

        /// ✅️ `diff_grammar_conformance_law`: the diff grammar recognizes real `print_diff`
        /// output for every representative `SemioDiff` (`diff::demo_diff_cases()`), incl.
        /// `NoChange`, all 13 same-kind nested tags, and `Replace`.
        #[semio_framework_async_macros::async_test]
        async fn diff_grammar_conformance_law() {
            let grammar = semio_framework_dsl::parse_grammar(crate::io::text::diff::COMPONENT_GRAMMAR_SEMIO).expect("parse diff grammar");
            let recognizer = semio_framework_dsl::Recognizer::compile(&grammar, &semio_os_kernel::os_dsl::grammar::family_fragments().expect("OS family grammar"), semio_os_kernel::os_dsl::grammar::product_macros()).expect("selected grammar fragments");
            for d in diff::demo_diff_cases() {
                let printed = d.print_diff();
                assert!(recognizer.recognize(&printed).unwrap_or(false), "diff grammar did not recognize {printed:?} (from {d:?})");
            }
        }

        /// ✅️ `protocol_walk_law`: `walk_protocol` against REAL bytes for all three facets —
        /// snapshot pack (`encode_pack`, envelope-unwrapped first), every demo mutation's
        /// `encode_op`, and every demo diff's `encode_diff` — asserting `consumed == bytes.len()`.
        #[semio_framework_async_macros::async_test]
        async fn protocol_walk_law() {
            let pack_spec = semio_framework_dsl::parse_protocol(crate::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO).expect("parse snapshot protocol");
            let packed = pack::snapshot::ArtifactPack::encode_pack(&snapshot::demo_semio_snapshot());
            let (_, inner) = store::semio_format::unwrap_binary(&packed).expect("unwrap semio envelope");
            let trace = semio_framework_dsl::walk_protocol(&pack_spec, &inner).unwrap_or_else(|e| panic!("walk_protocol(pack) failed @{}: {}", e.offset, e.message));
            assert_eq!(trace.consumed, inner.len(), "pack walk did not consume every byte");

            let op_spec = semio_framework_dsl::parse_protocol(crate::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO).expect("parse mutations protocol");
            for mutation in mutations::demo_mutation_cases() {
                let bytes = mutation.encode_op().unwrap_or_else(|e| panic!("encode_op failed for {mutation:?}: {e:?}"));
                let trace = semio_framework_dsl::walk_protocol(&op_spec, &bytes).unwrap_or_else(|e| panic!("walk_protocol(op) failed for {mutation:?} @{}: {}", e.offset, e.message));
                assert_eq!(trace.consumed, bytes.len(), "op walk did not consume every byte for {mutation:?}");
            }

            let diff_spec = semio_framework_dsl::parse_protocol(crate::io::binary::diff::COMPONENT_PROTOCOL_SEMIO).expect("parse diff protocol");
            for d in diff::demo_diff_cases() {
                let bytes = d.encode_diff().unwrap_or_else(|e| panic!("encode_diff failed for {d:?}: {e:?}"));
                let trace = semio_framework_dsl::walk_protocol(&diff_spec, &bytes).unwrap_or_else(|e| panic!("walk_protocol(diff) failed for {d:?} @{}: {}", e.offset, e.message));
                assert_eq!(trace.consumed, bytes.len(), "diff walk did not consume every byte for {d:?}");
            }
        }

        /// ✅️ `fixture_honesty_law`: the shipped `.dsl.semio`/`.pack.semio` fixtures are GENUINE
        /// `print_dsl`/`encode_pack` output of `snapshot::demo_semio_snapshot()` —
        /// `parse_dsl(fixture) == demo()`, `print_dsl(demo()) == fixture` (byte-for-byte), and the
        /// pack twin — so the fixtures can never silently drift back to a fake.
        #[semio_framework_async_macros::async_test]
        async fn fixture_honesty_law() {
            const FIXTURES: [(&str, &str, &[u8]); 2] = [
                ("envelope", include_str!("../../../🖼️assets/🌐️envelope/🗣️.dsl.semio"), &include_bytes!("../../../🖼️assets/🌐️envelope/🎒️.pack.semio")[..]),
                ("demo", include_str!("../../../📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio"), &include_bytes!("../../../📚️examples/🎬️demo/🖼️assets/🎒️.pack.semio")[..]),
            ];

            let demo = snapshot::demo_semio_snapshot();

            for (example, fixture_dsl, fixture_pack) in FIXTURES {
                assert!(fixture_dsl.len() > 64 && fixture_pack.len() > 64, "{example}: the shipped fixtures must carry real content");

                let parsed = <snapshot::SemioSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(fixture_dsl).expect("parse shipped .dsl.semio fixture");
                assert_eq!(parsed, demo, "{example}: shipped .dsl.semio fixture does not parse back to demo_semio_snapshot()");
                assert_eq!(pack::snapshot::ArtifactDsl::print_dsl(&demo), fixture_dsl, "{example}: print_dsl(demo_semio_snapshot()) drifted from the shipped .dsl.semio fixture");

                let decoded = <snapshot::SemioSnapshot as pack::snapshot::ArtifactPack>::decode_pack(fixture_pack).expect("decode shipped .pack.semio fixture");
                assert_eq!(decoded, demo, "{example}: shipped .pack.semio fixture does not decode back to demo_semio_snapshot()");
                assert_eq!(pack::snapshot::ArtifactPack::encode_pack(&demo), fixture_pack, "{example}: encode_pack(demo_semio_snapshot()) drifted from the shipped .pack.semio fixture");
            }
        }
    }
    //#endregion 🔖️ConformanceLaws
}
