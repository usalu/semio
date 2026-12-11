# Combined Pool Filter Journey

The full sourcing journey now tests the simultaneous query, module, typology and minimum-availability filters in English and German. It checks the exact matching rows, conflicting typology and module selections, and a complete reset. The existing session and runner report page errors and Sourcing runtime faults.

An independent extraction of the 12 catalogue fixture records found that query “200” matches Glulam (24), KVH (60), and Steel IPE (12). The Beams / Solid Timber / minimum 25 intersection contains only KVH; Beams / Steel / minimum 25 contains none. Selecting Slabs with the Solid Timber path also produces no matches.

TypeScript's parser reported no syntax diagnostics for the modified journey. No browser run or build was started; actual browser behavior remains to be verified by the accepted full runner against its ready host.
