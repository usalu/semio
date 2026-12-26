# Typed footprint actions on the staged Pages build

The frozen Energy descriptor includes Add footprint corner, Finish gesture, Cancel gesture, and Set drawing height as public actions of the model window. The acceptance helper now finds Actions inside that specific window and uses its normalized action form IDs. Success for an argument-bearing action requires clicking its Execute button. An already expanded form stays open for repeated entry.

The earlier replay left the shell Artifact panel open over the model controls. The second Execute control was mounted and enabled, but the panel covered the left side of the model window. After closing Artifact and Inspection through their tabs, the staged browser accepted three typed corners, rendered each preview point, produced a triangular roof at exactly four metres, and cleared a later typed point on cancellation without creating a zone. Run `20261226T155255424Z-42405-mvd1aq` passed the entire positive workflow with zero console errors. The 78 drawing scenario now follows the same panel navigation for its typed actions.

The extended replay entered and previewed all four points of a crossing footprint, submitted Finish gesture, and verified the zone count stayed fixed. The expected self-intersection text was absent from the model window's result announcement. This remains a separate release issue from the valid typed footprint path. Run `20261226T155407484Z-50005-zok0na` reproduced it.

The typed action helper changes and regression live in the ticket acceptance suite. The staged application binaries have not changed in this pass.

The active shell replay showed primary and danger preview marks for the crossing. It displayed The shape is too small. The live planner checks untangled geometry before signed area. The new zero-area crossing fixture preserves that precedence in the existing native test. Three.js verified the shared center of the two proper intersection edges and the zero signed area. A fresh Energy binary is needed to verify the corrected message in Chromium.
