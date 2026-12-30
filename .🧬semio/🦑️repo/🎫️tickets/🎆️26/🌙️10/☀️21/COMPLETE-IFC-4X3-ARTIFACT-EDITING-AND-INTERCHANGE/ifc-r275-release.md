# R275 standalone IFC editor release

R275 is staged in the Pages checkout. The eight-file inventory totals 6,645,935 bytes with SHA-256 `6bfa034e11b3549152ed9e0aed4dd3042c84023a4287c103d5518b9e93bfa915`. The user retains commit and push.

Hide Selection and both restore actions work for authored grids in mixed and grid-only IFC4.3 models. Hiding a mixed grid removes its ten axes while retaining visible bodies. Hidden grid segments cannot be picked. Hiding the only displayed grid disables PNG and measurement until it is restored. The source IFC remains byte-exact. R273 reproduced the disabled Hide button in both models (`20261229T233131545Z-20347-aa5kog`). Exact R275 passed 9 tests and 88 assertions across grid visibility, independent Three.js bounds, mixed measurement, native draft restoration, and keyboard focus (`20261229T233829777Z-33998-xk9kjo`). [Grid visibility evidence](ifc-grid-visibility-release.md)

Strict candidate and ordinary validation passed (`20261229T233716352Z-32204-fxh6s3`, `20261229T233933833Z-35399-1s5miz`). Two independent bundles authenticated (`20261229T233816695Z-33812-dlrfqc`); guarded plan `87102824dcb232764a6a8d3be5a879f7dfee342fd2f981bd5cfb76a5a5ac58f9` applied successfully (`20261229T233926305Z-35287-adjjoy`). Ordinary package and checkout comparisons passed (`20261229T234000533Z-36001-ov5c6k`, `20261229T234006836Z-36153-6yk8g7`, `20261229T234021343Z-36556-qf4wb2`). The full exact Chromium sweep was launched (`20261229T234000494Z-36000-v5wxm9`).

Stock macOS WebKit 605.1.15 downloaded the native 366 × 414 PNG. Its decoded RGBA matched the rendered canvas, and the download matched the exact PNG Blob SHA-256 `8445b3e20c832b6bab97e1c74487f99557f6db83257cbcbe2489f3cf9d984307` (`20261229T234040346Z-37041-1w700m`). This used programmatic DOM activation.

The full R275 attempt stopped when dependency source fingerprints changed during the sweep (`20261229T234000494Z-36000-v5wxm9`). Focused results and independently verified WebKit PNG evidence remain valid.
