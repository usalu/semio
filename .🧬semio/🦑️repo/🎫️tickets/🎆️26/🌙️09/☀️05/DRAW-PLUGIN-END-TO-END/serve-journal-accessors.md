# Serve Journal Accessors

The installer snapshot failed because command and log readers accessed private journal fields. The current live callers were already changed to accessor calls, but the live journal had no matching methods. Eight read-only methods with parent-only visibility now return the existing values without exporting ownership or widening the Record type.

A tiny Rust verification was attempted through the repo tool registry, but it waited for the installer's machine-capacity grant and was cancelled to avoid a parallel build. The ongoing installer will provide full compilation verification.
