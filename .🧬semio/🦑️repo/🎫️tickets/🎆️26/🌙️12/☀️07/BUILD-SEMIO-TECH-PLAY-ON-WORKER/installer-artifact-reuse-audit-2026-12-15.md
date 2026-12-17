# Installer Artifact Reuse Audit

Run `20261216T030920423Z-68741-42c7f3` reported one distinct compiler error: E0425 for missing `observe::fixed_blocks` in `semio-framework-repo-cache-status`. The later occurrence repeats the failure summary. No other compiler error, final parent-memory refusal or panic was found in that log. The toolchain agent owns the source correction.

The run's phase ledger records 53 local unit restores, 334 unit compiles and 334 unit publications, with 316 fleet lookup misses. Completed published units can be reused by the next installation when their keys and validation match. The unit key covers toolchain, normalized arguments, source bytes, dependency artifact digests, selected environment and determinism contract; changing the snapshot alone does not necessarily invalidate unchanged unit keys, but a source, dependency, toolchain or relevant environment change can. Cacheability and retained artifacts also matter, so the counts do not guarantee future hits. Inspect the next run's restore and compile counts.

The whole `repo-release` fleet output uses the captured source digest as its source closure identity; the corrected capture therefore has a different whole-output key. Normal caching is the appropriate route; no fresh-generation or cache-bypass option is needed for this retry. No build, process or cache was changed during this audit.
