# BRep source linkage

The full run 20261230T194211477Z-53011-hj9xlk showed the missing prefix export. Earlier inspection missed the renderer model-file consumers because it searched only the framework modules subtree. Both model-file entry and conversion read a bounded carrier prefix and pass the full extent.

Restored `MAX_BREP_SOURCE_PREFIX_BYTES` as the fixed header plus maximum ID (1037 bytes), and made the carrier validator accept a prefix and declared extent while retaining the full-buffer default. It requires the complete source ID, valid UTF-8, bounded pack, and exact declared extent.

Regression 20261230T194405196Z-60283-cmccud passed seven assertions for full carriers, prefix validation, truncated claims, mismatched extents and invalid UTF-8. Independent esbuild linkage of both actual importers passed in 20261230T194417594Z-60970-jbte03. Full frontend linkage should be rerun.
