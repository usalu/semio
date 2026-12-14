# Bounded Scratch Storage Audit

On 2026-12-10, checked old semio checkout-test, captured-loaders, read-verdicts, scratch, kick, client-plan and jobs temporary directories, plus repository vitest-selection and cargo-manifest-gate caches. Their combined allocated size was approximately 2.5 MiB. No candidate meets the 1.5 GiB threshold. Live MCP stages and active recovery locations were excluded. No files were removed.
