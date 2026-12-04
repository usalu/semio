# FEM Provenance Recheck Progress

The finite physical claim recheck now emits a distinct aggregate phase with verified file count and verified claimed bytes against fixed totals. Memo hits and physically hashed files both count only after verification succeeds. Per-file hashing emits the current aggregate as a heartbeat, without exposing file paths. The progress sink admits recheck start and completion even within its normal throttle interval. The English and German diagnostics distinguish this phase from physical output verification.

The identity, memo eligibility, digest and length comparisons, bounded concurrency, deadline and cancellation checks remain in place. The memo algorithm is unchanged. Byte totals describe claims verified, not bytes physically read. A process that already loaded the previous code will not acquire the new reporting until restarted.

The language-neutral JSON fixture describes three files and their expected total. An independent Python calculation checked its counts and byte lengths; tests covered monotonic totals, changed-file refusal, the empty set, and existing custody checks. The diagnostic suite checked both languages against SQLite and checked repeated recheck phase boundaries. Focused runs passed: six filesystem tests and two diagnostic tests. The standard test-file wrapper waited on unrelated concurrent edit-health failures, so the focused suites were run using the repo tool registry. No Cargo build or live artifact modification was performed.

The physical observation's internal phase type excludes aggregate recheck events, preserving the existing deadline checkpoints while satisfying strict TypeScript. The physical deadline checkpoint suite passed all 81 assertions after providing its required caller-owned artifact directory; its generated output was removed.

The integrated strict no-emit TypeScript check of the production preflight entry point and its imported sources completed with exit status 0 after the resident planning and provenance checkpoint fixes.
