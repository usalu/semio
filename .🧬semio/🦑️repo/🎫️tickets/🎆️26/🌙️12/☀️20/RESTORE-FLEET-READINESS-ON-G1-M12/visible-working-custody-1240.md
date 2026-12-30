# Git-visible working custody refresh

At 12:38 UTC, a bounded Git status returned 16,509 rows and the selected current destination paths resolved to 14,071 distinct names. The metadata comparison found 11,133 current regular files matching earlier custody, 2,042 absent names and 896 regular file candidates with changed or missing metadata. The 896 candidates represented 9,168,642 bytes during selection. The observation and capture each pinned the same Git index SHA-256 `a0678d9b43b83a00eba0799cd0db4b4f96d2516c581201dc51b85549846cff72` before and after the operation.

The capture saved all 896 stable current files to the same-volume private custody directory `g1-m12-20261227-visible-delta-1238`. It read the original and the private copy through physically anchored descriptors, required matching contents and recorded original modes. Two files changed lengths between selection and capture. The verified current contents at capture total 9,169,014 bytes. The private intent and outcome ledger records every copy. A second implementation independently checked every stored length and SHA-256, the exact file set, exclusive private file mode and link count.

| Record | Value |
|---|---|
| Selection run | `20261227T123836447Z-15168-lrnb3i` |
| Selection SHA-256 | `9dd0c8932b94f5f8bf52f751229bc6888105f98b13532b570427b518d5052160` |
| Capture run | `20261227T123929462Z-17654-fyyvas` |
| Receipt SHA-256 | `bf201e0396e14589ff80f37982d5f92f944c4cb4b1978f47a1227323b4fa8fd9` |
| Working ledger SHA-256 | `dd9709e7e915a3cb73f5ef2f75175ed9b4e9bb81c0bd288f847c7655fbe8b1b2` |
| Independent Node readback | `20261227T123946684Z-18309-zqnnoo` |

This is a set of individually verified working files. The unchanged cohort was selected by metadata and earlier saved file existence. Absent names and ignored contents were outside the byte capture. The running checkout, Git index and remote replicas were read-only throughout the capture.

The queued large pack readback reported memory contention and other reservations ahead. At 12:39 UTC capacity summarized two waiters, 12 running grants and hard disk pressure with 12,125,540,352 bytes free. The local replica heartbeat at 12:36 UTC confirmed PID 8288 and a running supervisor under the local-only status scope. The native publication audit established no new accepted cut or qualified bootstrap among the four mounted Darwin ARM64 records. The separate [descriptor handoff regression](descriptor-handoff-review.md) passed five scratch cases and leaves process execution and continuous authority open.
