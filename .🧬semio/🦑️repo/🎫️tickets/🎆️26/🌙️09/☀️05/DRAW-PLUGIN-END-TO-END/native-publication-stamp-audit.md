# Native Publication Stamp Audit

The cache opening module declared `native.publication` against the native storage schema, but the closed format-stamp table contained no such entry. The declaration threw during module loading. No resource binding, guard, publication stamp value, or other reference to that identifier existed. Removed the orphan declaration and its unused imports; the existing graph-image format stamp remains in its owner. The existing format-stamp suite checks that producer declarations and table entries match and compares all live values with an independent oracle.
