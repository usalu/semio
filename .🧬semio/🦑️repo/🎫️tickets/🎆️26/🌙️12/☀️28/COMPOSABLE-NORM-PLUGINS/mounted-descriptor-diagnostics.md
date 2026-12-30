# Mounted descriptor diagnostics

Mounted preflight traverses every reachable owner it can verify and reports all descriptor refusals before ordering the graph or starting the host build. The rejected owner's dependency claims cannot extend the verified closure. Any refusal rejects the entire publication. A normal dependency cycle still reaches the existing ordering check when every descriptor can be read.

The regression initially emitted only the Energy refusal (`20261229T161117110Z-42674-i7ofws`). The same staged catalog now reports both Energy and Product Data and agrees with a SQLite check against the neutral authored group roster. The combined focused suite passed 138 tests with 480 assertions (`20261229T161213536Z-44884-eh251o`). Running the actual default preflight against the live source reported the exact 26 broader-group owners in one call (`20261229T161222534Z-45326-fdunmd`).

The official `components describe` command was submitted for those 26 owners using the release model facet and a managed source snapshot. It remains at the native launcher admission gate. All six Norm descriptors continue to pass the mounted Norm slice.
