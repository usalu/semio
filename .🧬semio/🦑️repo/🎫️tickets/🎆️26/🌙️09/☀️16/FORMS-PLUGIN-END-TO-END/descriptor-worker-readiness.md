# Descriptor worker readiness, 19:43 UTC

No Darwin worker was verified ready, with at least 2072 MB scheduler headroom and writable graph backing. g1-m21 reports setup ready and registered, but host shows pressure/no-headroom (3.0 GB available); graph headroom was not measured. g1-m14 is host-free but dependencies setup fails compiling repo-cache-custody. g1-m07 and m17 are stage-held; m08 is replica-catching-up; m16 withholds cargo/run after native image failure; m15 withholds cargo/run; m03 and m10 have stale readiness loops. g1-m18 is stale with a confirmed graph shortfall.

repo fleet run --on=<origin> requests exactly one worker; --on=any chooses eligible workers. The documented CLI has no per-worker exclusion option; choosing a named worker is supported only after its readiness and action-specific capacity are confirmed. Host free RAM/disk alone does not establish graph image write headroom.
