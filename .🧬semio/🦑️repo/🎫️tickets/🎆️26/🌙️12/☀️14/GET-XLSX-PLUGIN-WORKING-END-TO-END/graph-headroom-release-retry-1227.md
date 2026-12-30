# Graph cache headroom and Pages retry

The original native Pages run, 20261227T043114559Z-20815-wgmz2h, reached graph planning and then exited 1. Its terminal refusal was graph-headroom-shortfall, reference e8307e8c. It measured 704,933,888 available bytes against 1,073,741,824 required for publication. The run used an older planning snapshot while 2,384 of its live source files changed.

The shortfall was on the mounted 6 GiB graph image, not the host data volume. Read-only inspection measured 688,692 KiB available in .cache/b/g/m and 17,441,284 KiB on the host volume. The selected graph directory used about 5.15 GiB, including 1,449 unsealed partial segments totaling about 4.76 GiB. See [graph recovery audit](./graph-storage-recovery-audit.md) for guarded collector ownership.

The first targeted collector rejected an unsupported time flag on the installed sealed driver. The supported `repo cache gc --area=graph-inference` then exited successfully in run 20261227T084005579Z-18094-8s80t9. Although its generic removal count reported zero, independent before-and-after filesystem readings show free space on the same mounted graph device rose from 688,692 to 2,127,756 KiB. No build image was deleted manually and no process was terminated.

I restarted `repo run @semio-tech/framework-os-dev:build-local-site-stdio-xlsx-react-release --configuration=release --parallel=1` after confirming the prior process was terminal and free space exceeded the publication floor. The replacement process was initially queued for host capacity. The original component provenance retry remains live. Fresh artifact validation and Pages staging are pending.
