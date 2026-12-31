# PSD compression manifest

The PSD workspace already declared the compression package and its source implements the codec. The package manifest was missing. Added the declared package with its existing workspace dependencies on deflate and value, and added the corresponding path-package dependency edges to Hub’s lockfile. A locked native build retry is needed to validate admission.
