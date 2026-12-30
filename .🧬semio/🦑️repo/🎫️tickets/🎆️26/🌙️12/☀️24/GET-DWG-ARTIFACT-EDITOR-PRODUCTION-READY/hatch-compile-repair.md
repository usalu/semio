# Hatch pick compile repair

The frame scan now collects ambiguous line/arc components for the existing fail-closed region and boundary overlap checks. Previously that match omitted the Ambiguous variant and failed Rust exhaustiveness checking.

The language-neutral fixture `interior-branch-away-from-pick-ray` places a branched chain inside the hatch frame but away from the initial horizontal pick ray; the expected result rejects the hatch. The existing Rust fixture test consumes this case.

Validation: `repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/hatch-pick-oracle.mjs` passed all cases, including the new branch case and the existing disjoint branch case. The Rust fixture test was not run separately; the parent task owns the shared compile run.
