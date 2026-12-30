# SfM public geometry test split

The two-view, triangulation, PnP, global averaging, loop closure and pose-prior test modules now run under an SfM-owned public-geometry integration target. Their test bodies remain in their original files and the private five-point diagnostics remain in the unit-test closure. The target uses the existing public SfM synthetic scene, geometry, camera and numeric contracts.

Offline locked Cargo metadata succeeded. A targeted repo limits check reports the SfM unit-test closure still over the active-line limit at 4,457 / 4,000; its 233,052 / 262,144 source bytes are near the limit. No compiler or test execution was started during the browser release. Further reduction needs a separate audited production or test boundary.
