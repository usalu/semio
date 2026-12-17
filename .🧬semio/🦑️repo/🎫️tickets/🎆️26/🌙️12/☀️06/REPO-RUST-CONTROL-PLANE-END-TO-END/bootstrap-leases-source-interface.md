# Bootstrap leases before a workspace dependency binding

The product-store producer guard and Cargo preparation replay both used a bare workspace package import for the lease interface. At the point the sealed trampoline loads, that package may still be unavailable through the consumer's checkout binding. Both now import the package owner's declared lease export directly from checked-in source. This removes the dependency-binding prerequisite from the startup closure while keeping the same lease implementation and owner.

The live import reproduced the missing process package at the dependency producer in `20261217T030310993Z-70542-4aauwo`. The independent baseline bundle found two workspace-bound lease imports in the sealed/trampoline closure in `20261217T030359681Z-71099-kfza15`. The updated source fixture, independent Python filesystem check and Bun closure scan passed in `20261217T030833239Z-74063-ihtqk3`. Both source modules resolve to the authored export, and the same closure contained zero workspace-bound lease imports.

The real sealed and trampoline modules imported in `20261217T030554785Z-72240-yq9h0a`. Workspace dependency availability was also changing during that run. The separate closure test provides the evidence for removing the specific import dependency.

The current source owner authenticated both live directory receipts and confirmed an open namespace fence in `20261217T030219360Z-69909-06wd4x`. The native reader subsequently authenticated both live backings in `20261217T031004725Z-75275-n3o7bn` after correcting fold-safe directory observation. Those reads exercise backing authority and do not establish that the dependency publisher has finished republishing the workspace binding.

## Current workspace and release check

At `20261217T031110430Z-76116-6enl3m` the local Repo workspace link was still dangling. A later owner observation in `20261217T031121972Z-76275-b83hd4` found the workspace process package resolving to its authored source and TypeScript and Ajv resolving in one Dependencies generation. The same read confirmed both live directory receipts and an open lease fence. See the [attachment audit](lease-dependency-attachment-readonly.md) for the read-only authority and the native case-fold correction. The separate MCP ensure call timed out, so the positive link result is from the read-only owner observation.

The ordinary frozen release preparation retried in `20261217T031247768Z-77772-zgkanq` and exited 1 during source inventory. A dot-temporary checkout entry disappeared between enumeration and stat. The stack points to the shared stable-tree snapshot reader. This failure must be handled through the bounded concurrent-edit policy so a release cut is never published from partially observed source.
