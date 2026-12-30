# Vite asset warnings

Compared every one of the 45 root `/🖼️assets/...` paths reported unresolved in `🗑️generated/site-pages-layout-verify.log` against `site-pages-current` and `site-pages-layout-verify`. All 45 exact files exist under both output roots, including the dark cursor SVGs and fonts. Vite leaves the root URLs unchanged for runtime resolution; these warnings alone do not indicate missing static files. HTTP responses were not tested.

The same log reports three relative `new URL` warnings for wgpu component JavaScript, wasm, and a frame worker. No matching filenames were found in the candidate output tree at inspection; the build was still in progress and their runtime use and resolution were not checked. These warnings require separate verification after output settles and cannot be classified as runtime failures from this inspection.

A loopback HTTP HEAD probe against the finished layout diagnostic returned success with nonzero content length for all 45 flagged root assets. The three relative WebGPU module paths remain outside that probe.
