# Retained aa8a Workflow Release Static Check

The held `aa8a1153afa3` catalog identifies Puzzle and Sourcing component manifests in the Hub workspace. Both files and their Hub lock rows exist; all three direct dependencies in each manifest resolve to an existing path or workspace declaration and a matching lock edge. The native `semio-os-run` binary manifest and root lock row exist; all 24 direct dependencies have corresponding workspace/path and lock edges. This bounded TOML census does not evaluate transitive source, features, package version ambiguity, cfg, generated inputs or compilation.

The registered `repo limits` explicitly refused the held snapshot manifest as outside the checkout; therefore there is no frozen native source-limit result. No workaround or build was run. The bootstrap still requires exact source, real release compiler receipt and held verified models. No concrete early direct manifest/lock mismatch was found.
