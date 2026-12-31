# Component serial admission

The governed browser-site component driver supplies its compiler store environment to the native component pass. That pass reads `CARGO_BUILD_JOBS` through `localCargoJobserverTokensV1`, caps it at the admitted slot count, logs a reduction, creates that jobserver and supplies the selected count to Cargo. The supported `CARGO_BUILD_JOBS=1` therefore asks this component pass for one local compiler token while preserving its normal host memory admission. The optional `SEMIO_OFFLOAD=never` prevents remote slots, but is a separate choice.

The policy can automatically use the per-unit grant-growth port for a local-only or final-only pass, but only with one token, exactly one pass, no independent jobs, no stage-after dependencies, no remote slots, and a verified positive parent memory allowance. If any predicate is absent, that automatic path is not active. The new run 301 had not reached the component-capacity/jobserver line at inspection, so neither the cap nor actual growth is yet a runtime result. The enclosing memory floor remains enforced.

Run 298's `admission-tempfail` records are capacity refusals for units waiting while Cargo holds unit locks, not Rust diagnostics. An arbitrary larger timeout or parent environment bypass is not established as a supported solution. No build, configuration edit or policy change was performed in this audit.
