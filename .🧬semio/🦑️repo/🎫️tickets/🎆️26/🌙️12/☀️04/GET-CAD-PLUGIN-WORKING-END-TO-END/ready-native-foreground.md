# Readiness native foreground deferral

The native readiness bootstrap invokes installation work but did not carry the existing foreground-deferral signal. Its authored stage now has a separate backgroundInstallation flag; the existing readiness decision recognizes that flag or the established installsBinary flag. Repo-MCP remains the only installsBinary stage, preserving generation tracking and supersession. Existing readiness age, foreground aging, first-install, recovery, inflight and cancellation logic remains unchanged; no running stage is stopped.

The neutral stage fixture and independent SQLite comparison cover native, repo-MCP and ordinary dependency stages, including sole binary ownership. The exact deferral function ran in a Node VM for native, running, first-install, stale-launcher and expired-wait cases. The existing actual-loop Bun test was changed to exercise a pending native stage but was not run during CAD.
