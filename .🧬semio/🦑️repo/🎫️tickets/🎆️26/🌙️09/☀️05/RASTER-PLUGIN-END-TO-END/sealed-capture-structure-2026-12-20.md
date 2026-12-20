# Sealed Capture Structure

The promoter requires directory identities and observations for every captured closure, but fresh installed memo captures did not retain them and memo replay returned no structure. The authorizer now retains fresh structure when a memo is requested, and carries the validated memo directories and observations through both full and partial replay. Installed and workspace-source selection is unchanged.

The existing portable-directory fixture revealed that POSIX accepted backslashes as a single name, omitting ancestors; those paths are now refused. A shared read-session test also exposed that cached bytes could be paired with a replaced parent: capture ancestry now uses the existing session directory-identity map and rechecks it.

The installed cold, warm and partial regression was red before the fix. Capture, ancestry and promoter option/structure tests pass (8 tests, 47 assertions, run 20261220T150154560Z-5299-p0n1vl); the installed test constructs a promoter tree and uses SQLite as an independent count oracle. Authenticated g1-m04 already held memo structure in its peer source, but lacked the live session-ancestry change (run 20261220T150214897Z-6087-sb5o2u). Files changed: authorizers/🟦️.ts, authorizers/🧊️memo/🟦️.ts, and authorizers/🧪️tests/🧊️memo/capture-structure.test.ts. No full promotion or Cargo build was started.
