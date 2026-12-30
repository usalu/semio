# The five closure tests

Check: `sh apply.sh`. Write: `sh apply.sh --apply`. No tsc run yet.

| Test | Was | Cause | Now |
|---|---|---|---|
| absent-package | 0/1 | Real defect in the captured loader: a directory that does not resolve (empty, manifest without its main) counted as installed drift, so the stage refused for ever. The test also published no contents. | 1/0 |
| mismatch | 1/2 | Environment of my run: its artifact folder must lie in the tree. | 2/0, no change |
| selection | 0/1 | In no test suite and without a declared envelope, so never run. | declared and registered; NOT verified |
| cache-root-refusal | 0/1 | Same. | declared and registered; NOT verified |
| kernels | 6/2 | Real: see below. | 4/4 on live, unchanged here |

Also registered in `build-source-tree`: `captured-owned-import` (4/0) and absent-package.

`selection` and `cache-root-refusal` need a private repository below a short checkout path, which no copy in the scratch folder has. After applying: run the suite `build-source-tree` once.

The loader change was run against the 54 files of `🏛️sealed/🧪️tests` and `🚚️launch` with and without it: the same results (one 120 s timeout under load, 6/0 alone).

## Open: kernel headroom is red on live

Four command kernels exceed 3/4 of `maximumSourceBytes` (50,331,648): utility 51,871,602, runtime 50,574,825, task 50,449,813, cache-ledger 50,428,127. The runtime kernel was 45,917,174 on 2026-12-19: +4.7 MB in four days. The bound is not raised here; the law asks the landing that grows a kernel to cut it (largest single file of the utility kernel, the only one measured: `library/🔣️taxonomy.json`, 1.4 MB). The kernel test is in no suite, which is why nobody saw it.
