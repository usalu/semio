# BIM plugin progress at 23:06 UTC on December 13

Fixed IFC4 classification source admission in the private candidate. The editor normalizes IFC4 exports as `ifc4`, but classification previously accepted only `ifc` and `bcf`. The classifier now uses the same schema function as normal command dispatch. The extracted Rust regression verified that IFC4 and BCF pass, and IFC2X3, the invalid alias, a missing format, completion, and an occupied graph fail. Run `20261213T230440750Z-29577-bsatp8`.

The 712-path candidate inventory is `5117976231a5b861636b84196e737f009181535014dba2fd2eb8d50278e3fe20`. Its source staging passed in `20261213T230516326Z-29691-cj2u9d` and guarded link-only validation passed in `20261213T230546833Z-29819-fj4z03`. Editor postimage `4fe92a61a3c099d93e6aa57c8310e86a926efd441f1259208882c7d1b8654014`. No shared product files were changed.

## Normal editor route

The normal export step already retains the current snapshot and authenticates operation, generation, canonical revision and snapshot pointer each turn. The paid IFC4 and BCF methods still require a dispatcher with a capability check derived from actual source and graph support. Rich IFC4 and BCF currently fall through to rendered inference, and IFC2X3 already has a separate cold path. The paid route needs the property chain, classification progress and retirement, wall connections and freeze, plus the same-graph issue target step for BCF. The corrected format guard is one prerequisite.

## Ownership and memory

A whole-owner move exceeds the 4,096-byte comparison threshold on the verified layout lower bound. I confirmed that the exact 4,096-byte copy, capacity and release grant in this candidate belongs to the Office opening-order fixture. The editor export fixtures use separate, larger profiles. The earlier threshold comparison establishes a bounded-copy limitation and does not establish that the registered native export uses that same grant. The queued native process is still waiting for a fleet memory reservation, which is a separate constraint.

The current framework has genuine field-by-field initialization through worker admission and through native typed storage seed templates. Both still reserve one contiguous allocation for the target type at once. The existing paid list append also reserves a full element and charges for moving it from an input option. For a strict 4,096-byte capacity profile the solution needs independently allocated and retired cohorts. The framework audit lists the exact inspected sources in `ifc-writer-large-owner-framework-audit-2302.md`. Framework sources were read from the live tree since they are outside the candidate inventory.

Fresh browser, installed Stdio, WGPU, and complete IFC2X3 acceptance remain open. No new heavy process was launched while the native job was waiting.
