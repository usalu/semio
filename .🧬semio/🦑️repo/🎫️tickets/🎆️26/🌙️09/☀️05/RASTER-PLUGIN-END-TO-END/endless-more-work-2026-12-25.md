# Cancelled import that never ends (read on l2n; not reproduced, nothing compiled)

**Which owner.** By reading, the mounted worker's close: `drive_typed_operation_worker` lends a closing operation `policy.close` cut to the host's remainder and never covers a larger demand (other close paths do, with `covering_close_grant`). An unfunded step returns zero progress, the turn still reports more-work, and the stall detector only watched producer builds. The demanded figure is not known; the fault text will name it.

**Not the natural publication slot**, as far as this symptom goes: the page's lane waits on `more-work`, and the slot's own wait does not lend or ask a grant. Not proven.

**Patch** `worker-close-never-stalls-silently-on-l2n.patch`: cover the demand up to the host's lend; after the ceiling, fault with demand and offer. **Limit:** a demand above the host's own lend still cannot be paid; the fault ends the wait for the page only if the terminal reaches it while the close stays open.

**Law not written** (cancel at every stage of a small PNG import, then a command within N continuations): needs the plugin harness and a build; nothing heavy runs before the restart.
