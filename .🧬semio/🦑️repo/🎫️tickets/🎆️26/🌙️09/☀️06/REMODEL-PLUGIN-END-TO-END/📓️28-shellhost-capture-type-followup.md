# ShellHost capture type follow-up

The open-document owner now keeps the actual abort controller in a stable local binding and installs that same controller on the session. Manual capture snapshots the optional session abort signal and combines it with the task signal when present. The browser library host type now declares its existing `captureRevision` binding. The library currently does not consume that callback, so its presence does not establish a fresh-history revision fence.

The requested strict TypeScript invocation reports no diagnostics in the two capture callers or the changed DocumentLibrary host type. The overall compiler still exits 2 on other dependency diagnostics, recorded in `🗑️generated/28/shell-capture-types-followup.log`.
