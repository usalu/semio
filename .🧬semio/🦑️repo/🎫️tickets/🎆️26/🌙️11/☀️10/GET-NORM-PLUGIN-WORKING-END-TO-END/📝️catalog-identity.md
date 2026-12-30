# Norms catalog identity

Catalog assembly now matches each plugin to the source with its authoritative component owner and deployment directory rather than relying on independently ordered lists. Missing or ambiguous matches fail. The publication check compares each catalog core to the adjacent descriptor’s manifest plugin ID and rejects mismatches or missing descriptors.

The language-neutral fixture reverses structural and materials source order. Targeted tests passed for identity mapping, assembling and decompressing each published core, rejecting a swapped catalog, and the existing assembly scenario (3 tests). No site staging or Pages files were touched.
