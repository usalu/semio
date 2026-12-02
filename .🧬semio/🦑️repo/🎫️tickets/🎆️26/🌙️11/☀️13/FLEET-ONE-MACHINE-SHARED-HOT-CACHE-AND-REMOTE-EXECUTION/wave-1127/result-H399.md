# Result H399 (repair partner)
Restaged on live (merge only unless stated):
- H373: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H399/H373 (gates file merged; land with --rebase; not re-checked).
- H384: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H399/H384 (merged; own land check: limits passed, typecheck FAILED (live-reds like r285), suite-law FAILED at 549 s on capacity waits; stopped while tests gate waited at load 35-59; H380's h384b saw the same).
- H390: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H399/H390 (merged on live after H382; check queued behind slots H400/H397/H398 since 20:24, log T/🗑️generated/H399/check-H390.txt).
- H341 (MY/H392/H341): check stopped in Rust gate after typecheck passed; not proven. H388 not run.
Open: H382/stage-2 needs its own restage on live (stale: land flow, README, replica/🟦️.ts) after H390 lands.
