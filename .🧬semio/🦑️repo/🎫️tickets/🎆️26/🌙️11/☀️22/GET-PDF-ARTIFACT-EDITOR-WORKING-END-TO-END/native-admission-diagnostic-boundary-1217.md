# Native Admission Diagnostic Boundary

The graph query source now reports fixed authority, worker-contract, language and storage-backend preflight codes through the existing bilingual template. Ordered short circuiting and refusal behavior are preserved. Storage contract mismatch and backend selection remain under one storage code. The existing public storage API and generated graph ingress schema are unchanged.

The authored preflight schema and neutral cases were validated by Ajv. The adjacent SQLite oracle matched all five ordered reasons in managed run `20261217T160258280Z-34074-ucn9nj`, with six passing assertions. The matching Rust fixture is `semio-framework-repo-cli::repo_cli::build_queries::native_preflight_matches_neutral_cases`. Native compilation and actual installed CLI behavior remain pending.
