# B0 release failure

The active `release-browser-descriptors-jan01-0558-serial.log` reports `release-00-lean-b0 release 🌎️hub: exit 101, 0/1 component(s) linked, 580 unit(s) in 1519 s`. Its unit-cache attempt is `b9e283fb02a03ebc6697759dd93a60ef17e2bebdfd414554b9d89f981fdf6668`. No Rust error diagnostic was found in the release log; the precise failed unit and cause are not established. The B1 pass continued and reached 636 units. No build or intervention was performed.

The separately retained `cargo-release-00-lean-b0.log:69027–69033` identifies the cause: `semio_framework_manifest_arg_schema` host compiler broker waited 120 seconds while Cargo held unit locks; parent memory wait limit yielded `[admission-tempfail]`, wrapper exit 75, then Cargo exit 101. The unit was not run and this is not a compiler error. The log states completed units remain available and suggests retry with capacity or an eligible worker; no intervention was made to the ongoing B1 pass.
