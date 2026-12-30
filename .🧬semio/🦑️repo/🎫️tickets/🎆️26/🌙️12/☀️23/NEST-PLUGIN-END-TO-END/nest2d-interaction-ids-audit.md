# 2D interaction identity migration audit

The scene interaction codec uses distinct copy: and linear:copy: prefixes and parses copy numbers from the right. Source review checked planar and linear keyboard selection, pointer and hover production, held gestures, tree topology, inspector matching, and paint selection. The inspector receives the preview-merged document, so solver-only rows use encoded copy keys and retain raw human-readable labels.

The shared scene fixture still used raw copy keys in operations and snap input arrays. Those arrays now use copy: keys, and the temporary prefix conversion in the operations unit test was removed. Geometry hit expectations, typed handle selections, pose keys and result labels remain raw intentionally.

This was a static audit and fixture correction. No native build, mounted interaction or live solver test was run; this is not a completeness proof for all consumers.
