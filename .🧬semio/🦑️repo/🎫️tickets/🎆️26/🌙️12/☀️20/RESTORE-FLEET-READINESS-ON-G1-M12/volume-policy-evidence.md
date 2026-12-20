# Volume Policy Evidence

The readiness loop reported that `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🔣️.json` was missing. A read-only local file comparison subsequently reported that the path could not be accessed. `repo replica restore --path ... --dry-run --json` found zero deletion records for that path. A read through the fleet mesh on g1-server also returned `missing`. The path is listed in the local Git index, but that does not establish that its indexed bytes are the current intended shared version.

No restore or write to the path was performed. Recovering a historical version without knowing why the shared tree lacks it could overwrite concurrent fleet work. The updated trampoline test run remained active at the last observation and had promoted snapshots using held-back proven importer bytes around this hole.
