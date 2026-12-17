# Sealed Loader Failure Diagnostics

Two historical promotion runs, `20261217T004356231Z-29128-8m9mpa` and `20261217T004355444Z-29084-mwwv9v`, kept a sound sealed snapshot and reported the location in the generated candidate loader. Both full run logs displayed code-frame line 112 as the explanation and omitted the actual exception. Column 1047 is inside `fs.openSync` and column 1633 is inside `fs.lstatSync`, both against the snapshot filename. The historical output cannot establish the exact errno.

The producer's `rowOfLoadFailureV1` recognized Bun's lowercase `error` and JavaScript exception names ending in `Error`. A standalone native exception such as `ENOENT:` missed both alternatives, so a code-frame line could become the diagnosis before the blocked-record writer ran. The selector now recognizes native errno names and retains the existing exception prioritization and location. Candidate verification, publication, retries, and fallback retain their original control flow.

The later fleet status reported zero blocked partitions and showed successful publications for task (`ee7bfd594606`), utility (`640c3c10dd9c`), and cache ledger (`aad3082c6878`). The source changed again during the diagnostic reads and ordinary promotion also published utility `b01c4b3ae3ff` and task `92bbce5b2c20`. No failing historical candidate was recreated.

A separate run, `20261217T005507517Z-43225-zkpkrs`, supplied its own `SQLiteError: database is locked` with `SQLITE_BUSY` in the partition store's SQLite write path. The fixture retains the exact class and summary for this diagnostic. The SQLite write path and retry behavior were outside this diagnostic repair.

Runs `20261217T010103068Z-50616-bwlr86` and `20261217T010156536Z-51229-28yi0o` also displayed the `repo capacity status` self-check wrapper and its source frame. Two fixtures cover this wrapper with and without a later named exception.

| Read | Repo run | Outcome |
| --- | --- | --- |
| Historical log review | `20261217T005130723Z-38733-42cne6` | Both persisted logs omitted the exception |
| Producer and generated-loader review | `20261217T005346775Z-41745-y65xgr` | Identified the loader diagnostic selector and snapshot filesystem call sites |
| Exact generated-loader offsets | `20261217T005530846Z-43502-h8vfxj` | Mapped both recorded columns to filesystem calls |
| Authored Bun regression before the fix | `20261217T010156536Z-51229-28yi0o` | Expected failure, with the captured-loader location in place of `ENOENT` |
| Authored Bun regression after the fix | `20261217T010241507Z-51698-omj4wv` | All nine assertions passed |
| Independent Ajv and libuv errno oracle | `20261217T010406239Z-54174-xw7wq1` | All nine portable diagnostics matched |
