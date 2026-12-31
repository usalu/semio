# Bounded speed evidence reads

The installer and speed producer previously read each pinned model report with unbounded `readFile`, following symbolic links and ignoring cancellation. The verifier now requires a physical regular report, bounds it to 16 MiB, checks descriptor and named-file identity and timestamps around a bounded read, and honors the caller signal. The limit is an evidence allocation bound, not a speed target.

The previous verifier accepted an exact-byte symlink in the red test `20261230T184037880Z-18838-4u0x7t`. Focused speed proof, proof publication and suite tests passed 18 tests (`20261230T184109107Z-20187-i423zv`), including symlink, sparse oversized file and cancelled read. The disposable installer rejected the same-byte symlink without changing the checkout and accepted the restored fixture (`20261230T184154173Z-22454-d5l3v1`). No real candidate or installation was used.

The new 85-file authored suite digest is `4f426fbaa20c1aed8e9d60442af5b24b213b8886987d701778ec5672b6feadf3` (`20261230T184207756Z-23349-febgrt`). The bundle index and four proof records use a separate unbounded reader; this change does not bound them.
