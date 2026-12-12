# Cargo Snapshot Inputs

The managed Pack test run captured its changed Cargo manifest and missed both modified and newly declared Rust files. The manifest lives under its package's language directory. Its library and two named test targets live elsewhere in the source taxonomy. The incremental capture checked only the manifest directory while the journal had no relevant events.

The snapshot request now reads the selected Cargo manifest and includes the physical source directories of its authored library, binary, example, test, bench and build-script paths. The selected manifest subtree remains part of the request. The fresh, modified and removed sources in the sibling test directory are verified against the live tree. Paths outside the checkout remain ineligible.

The focused language-agnostic fixture reproduced the missing directory, and the complete 43-test snapshot advancement suite passed after the repair. Its final digest is compared with the independent Python oracle. The two-file scoped compiler check passed on its captured tree. Two other files changed during that compiler run. The managed Pack source check admitted all 106 inputs. Its Cargo unit graph had 139 units and reached the library and both named integration targets. All seven changed or newly declared paths were independently byte-compared against the pinned source. The actual native tests passed 21 of 21, including the 90-case Deflate regression.

The previous Bazel scope failure predates these changes. The independent Python walker of the live scope measured 538 paths with the previous receipt and machine-path imports, against the 512-path budget. The receipt change adds one path to that already-oversized scope.
