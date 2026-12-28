# 🛡️ The guards as promoted (27 December)

`promoted-guards-proof.py` rebuilds the code of each promoted command from its own content store, every file checked by its checksum, and runs eight cases on scratch partitions shaped like the hub's `.cache/b/r`: no image, content in `m`.

## Control at 19:19, versions from before the landing of 19:17:13

All nine commands held the same code of the movers. All eight cases moved the content, also while another process had a file open in it: the path of the Nx cache, the stray root, the torn receiver. The receiver was deleted. So the danger was real, not only read.

## First commands with the new version, 19:24

`preflight` (19:21:30) and `runtime` (19:24:04) hold the new code. A process with an open file and a file written just now keep the content in all six cases, with the holder named. All quiet: the path of the Nx cache still moves the content, with a note beside it; a torn receiver with an image is kept instead of deleted. How the quiet case ends for good: `adopt-rust-partition.md`.

## All nine commands, 19:30

Promoted: preflight 19:21:30, runtime 19:24:04, graph-query current 19:25:49, dependencies 19:27:04, graph-query pinned 19:27:22, cache 19:28:42, utility 19:29:19, ledger 19:29:52, task 19:30:00 (some were promoted again since). The full proof is in the paragraph above for each of them; output of the run in the message to the main session.
