# VDI 3805 Part 27 record check recovery

The stock trace reported missing 710.31 and 710.32 checks. The retained evaluator at `.cache/f/lost/1797002025000-000011-g1-m05/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🌡️ceiling-module-fields/🦀️.rs` contains the two match arms for corrections 27-0006 and 27-0007. Removing only these arms reproduces the live preimage exactly. After a guarded reread, the retained evaluator was restored. Sheet 27 dispatch, product record selection, native round-trip tests and trace entries remain present.

Full stock spec-trace verification run `20261213T020832491Z-55627-bmct6i` passed with exit 0: VDI3805 137, EN1998 86, DIN16798 29, and every remaining family reported ok. This is a static trace check; no Rust build was run.
