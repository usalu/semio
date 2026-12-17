# Graph memo temporary classification

The admission memo writer creates a sibling with a UUID suffix, writes and closes it, then renames it to the published segment. Readers accept only the exact published segment name. The graph closure proof previously classified neither the segment nor its staging name. A terminated writer could leave a large unrecognized file in the graph image and block recovery of its space.

The closure schema now recognizes exact segment names under `selected`. The classifier leaves the published segment available for graph replay and routes its atomic staging name through the existing orphan retirement path. That path requires native graph-image authority, checks file identity, and keeps recent temporaries. Similar names with a noncanonical sequence are still refused.

The controlled tests failed for both the production classifier and the independent Python oracle comparison in `20261216T090027374Z-2383-fxxim3`. After the change, **14 tests and 439 assertions** passed in `20261216T090050713Z-2850-9820q3`, including existing spill and writer-name checks.

Changed files under the graph headroom closure owner are `🧬️schema/🔣️.json`, `🏷️names/🟦️.ts` and `🧪️tests/⏳️in-flight-temporary/🟦️.ts`. The current Hub run uses its retained implementation. This source change alone does not reclaim any file from that running image.
