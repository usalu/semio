# Partial test-file plans

The public test-file dry run processes each selected file. It reports a refusal for each invalid input, keeps the runnable inputs in its JSON plan, and exits 2. The former Rust oracle branch returned early for an orphaned Python file. In a mixed request this discarded the partial plan or handed the request back to the script handler. The native Cargo and Go ownership refusal branches also returned early.

The Rust planner now records each individual routing refusal and continues inspecting the remaining selected files. One neutral fixture mixes a declared helper, an orphaned Python oracle, an explicitly uncompiled Rust target and a runnable oracle. The maintained Rust test checks the retained row and the order and wording of all three diagnostics in English and German. The independently executed Bun command reads the same fixture. It passed 12 assertions. Two ordinary public command comparisons also verified the exit code, JSON rows and localized diagnostics. The complete focused Rust owner suite passed 31 tests in 7.63 seconds. The new planner source postdates the running general release and still requires qualification through a newly built full binary.

[Native owner suite](🗑️generated/routes/mixed-refusal-native-suite.log) · [Independent command suite](🗑️generated/routes/mixed-refusal-retained-suite.log)
