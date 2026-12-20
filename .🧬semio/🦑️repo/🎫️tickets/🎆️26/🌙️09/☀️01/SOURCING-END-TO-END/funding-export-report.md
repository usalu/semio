# Native Funding Export Repair

The funded image contract imports a no-append funding receipt that was missing from storage. Storage now captures the exact parent lease directory and resource after backing validation, and exposes a receipt only for a joined, failed, unentered, no-append scope whose settlement completed and physical custody closed. The caller independently requires the original enforced exclusive hold-and-wait error for that resource and complete outer cleanup. Existing contention reporting remains separate.

Verification: inspected the caller, scope lifecycle and transaction acquisition. Focused runtime tests have not been run; the full launch is owned by the coordinating agent.
