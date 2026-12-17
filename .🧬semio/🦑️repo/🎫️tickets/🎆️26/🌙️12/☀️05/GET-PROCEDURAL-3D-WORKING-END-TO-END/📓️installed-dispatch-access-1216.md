# Installed dispatch access

Installer `20261216T175614560Z-73588-lw912h` compiled the corrected graph producer and stopped at E0616 because the installation facade directly accessed the private frontend field of `InstalledDispatch`. Its owner now exposes the immutable frontend captured for that invocation, and the facade uses the accessor. The distinct existing `resolve_frontend` behavior continues to recheck the newest selected activation for restarted MCP backends. The existing restart test now checks the accessor still points to the original selection after a replacement.

The two changed production files parsed in `20261216T180555243Z-89686-qdzir7` and `20261216T180555253Z-89687-rwt9sn`. A managed compile and native test remain pending.
