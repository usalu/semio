# Native XLSX clipboard run stopped in causal replication

Managed run `20261229T133816007Z-65333-ttv4ak` reached the warm Cargo lane `p438bf` on source snapshot `b1bc428d4374`. Cargo exited 101 while compiling `semio-framework-replication-causal`. The clipboard suite had zero executed cases. The native driver reports all 2,371 source files used by this run still matched live at its terminal check. The next verification must use the repaired causal source and the current clipboard source.

```text
error[E0425]: cannot find function `matches_prepared` in module `prepared_header`
  --> /Users/ueli/.l/3f08/s/repo-3/🧰️framework/🔨️modules/📡️replication/🔗️causal/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🔗️causal/🧩️atomic-group.rs:98:96
   |
98 |     pub fn matches_prepared(input: &(impl ByteReadSource + ?Sized)) -> bool { prepared_header::matches_prepared(input) }
   |                                                                                                ^^^^^^^^^^^^^^^^ not found in `prepared_header`

error[E0425]: cannot find function `edit_prefix` in module `prepared_header`

error[E0425]: cannot find function `edit_prefix` in module `prepared_header`
   --> /Users/ueli/.l/3f08/s/repo-3/🧰️framework/🔨️modules/📡️replication/🔗️causal/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🔗️causal/🧩️atomic-group.rs:100:132
    |
100 | ...sult<usize, ValueError> { prepared_header::edit_prefix(edit_id, output) }
    |                                               ^^^^^^^^^^^ not found in `prepared_header`

warning: unnecessary qualification
test-file: FAILED, 0 passed, 1 failed, 0 SKIPPED (not passed), 0 not run, 842 s
The 2371 files this command used are unchanged on the live tree: the result holds for it.
Result is bound to source snapshot sha256:b1bc428d4374 (root).
First failure (rustc) in semio-framework-replication-causal: error[E0425]: cannot find function `matches_prepared` in module `prepared_header` / Erster Fehler (rustc) in semio-framework-replication-causal: error[E0425]: cannot find function `matches_prepared` in module `prepared_header`
```
