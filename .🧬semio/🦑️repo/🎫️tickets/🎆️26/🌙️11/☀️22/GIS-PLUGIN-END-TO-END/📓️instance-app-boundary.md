# Instance App Source Boundary

Map v11 reported 263,663 production source bytes against the unchanged 262,144-byte ceiling. The live instance-app graph had grown to 264,083 bytes across 15 production files. Its Original-bound scoped child-query frame is now owned by the existing instance-children crate, together with its construction admission and checked typed borrow. The mounted instance keeps its existing query methods and reexports the same owner type.

The live instance-app graph now has 258,353 bytes across 15 files, leaving 3,791 bytes of headroom. The children manifest and workspace lock add its surface dependency. `repo limits` reports nothing near or over for both crates. A language-neutral JSON fixture describes the empty frame and a Rust test checks all three observable states; Node independently parsed and checked the fixture. The Rust test and Cargo resolution await the coordinated build.
