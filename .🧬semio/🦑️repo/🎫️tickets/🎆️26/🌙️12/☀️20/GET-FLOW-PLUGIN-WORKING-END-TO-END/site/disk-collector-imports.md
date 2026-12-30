# Disk collector source capture

The `worktree-cache-sweep` and `retired-overlay-volume` collectors built their mesh import names by concatenating a shared prefix at runtime. The sealed implementation source scanner records literal dynamic imports, so those three mesh modules were absent from the capture. The actual collector failed with an uncaptured import when disk recovery invoked it.

The two collectors now use literal lazy imports for the same three modules. Their reclamation policy, cancellation and ownership decisions are unchanged. The language-neutral fixture names the imports for each collector separately. The existing source scanner failed the fixture before the change (20261227T045343617Z-50810-l7qzgy). After the change it and the independent TypeScript parser both found each import, and all referenced files existed (17 assertions, 20261227T045431007Z-53783-7rlwh1). The existing collector registration test also passed (20261227T045441991Z-54409-21h6k0). No physical disk collector was run.

The running build uses its previously sealed implementation. A later normal tooling promotion must capture this source before that build can use the correction. The tests do not establish that any particular disk image is eligible for reclamation.
