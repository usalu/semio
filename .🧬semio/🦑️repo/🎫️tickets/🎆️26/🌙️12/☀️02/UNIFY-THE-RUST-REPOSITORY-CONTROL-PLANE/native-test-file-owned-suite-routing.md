# Cargo tests under suite directory rules

A public dry run for the native tool-report law selected the build-tool-setup suite and omitted its Cargo execution arguments. That suite also has host restrictions that do not apply to this Rust library. The neutral fixture reproduced the failure on its first platform, Windows.

The planner now honors explicit helpers and case ownership before routing Cargo and Go tests to their native package owners. The TypeScript reference passed twelve assertions for Windows, macOS and Linux, and the current public dry run identified the tool-report package, selected its library tests, and supplied the complete repo cargo command. The profile records 7.54 seconds in the retained test-file implementation. A separate Rust planner law uses the same fixture.

[Original plan](🗑️generated/routes/tool-report-test-file-plan.log), [reference test](🗑️generated/routes/native-suite-overlap-budgeted.log), [corrected public plan](🗑️generated/routes/tool-report-test-file-current.json) and [public dispatch profile](🗑️generated/routes/tool-report-test-file-current-profile.log).

Four routing controls also passed, including the independent Python reading of the suite registrations over more than 500 discovered files, exact authored feature selection, and the nested Cargo launch contract. [Control results](🗑️generated/routes/suite-overlap-regression-controls.log).

The current native Rust planner was compiled against a complete pinned Cargo dependency frame and independently selected the same package from the physical checkout in its dedicated test. The unoptimized harness took 11.26 seconds on the loaded macOS host. [Rust planner result](🗑️generated/routes/native-suite-overlap-current-frame.log).

A separate instrumented workspace resolver for this path observed 952 manifest reads, 6,563 other reads and 735 directory listings. It produced the matching Cargo library selection in 13.91 seconds under load. This measurement includes instrumentation and is separate from CLI startup. A faster owner lookup must still detect competing targets and changes to previously absent source paths. [Observation counts](🗑️generated/routes/suite-overlap-cargo-evidence-cost.json).

The frozen cc960 release against the current checkout returned the corrected Cargo selection via the retained build runtime and failed the native-dispatch assertion as expected. The successor check requires the native profile marker as well as structural plan equality. [Earlier release profile](🗑️generated/routes/cc960cabb08e-overlap-en.log).

The full focused planner executable also passed all 30 Rust tests in 7.56 seconds, including helper refusals, affected selection, Cargo ambiguity, Go execution and cancellation. [Full planner run](🗑️generated/routes/native-suite-overlap-whole-planner.log).
