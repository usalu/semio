"""Teaches the pending-preview law to name the silent gates of the turns that returned no preview."""
import os,sys; T=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path.insert(0,T+'/runtime-preview'); from rt_edit import edit
F='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🧭️ribbon-menus-and-surface-context/🦀️.rs'
edit(F,'        for turn in 0..256 {\n            semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx).expect("the preview turn renews its host turn");\n',
'        let mut gates = std::collections::BTreeMap::<String, usize>::new();\n        for turn in 0..256 {\n            semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx).expect("the preview turn renews its host turn");\n            semio_framework_job::StepLedger::clear_silent_gate();\n')
edit(F,'                settled = Some(turn);\n                break;\n            }\n','                settled = Some(turn);\n                break;\n            }\n            *gates.entry(semio_framework_job::StepLedger::silent_gate_ring().join(">")).or_default() += 1;\n')
edit(F,'(units quoting work -> steps, steps without progress)={quoted:?}");','(units quoting work -> steps, steps without progress)={quoted:?} silent gates -> turns={gates:?}");')
