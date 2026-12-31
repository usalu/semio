# 3D waiting-copy paging verification

The current tree already contains localized previous/next and numeric waiting-page controls, scene paging, stable selection identifiers, and a fixture checking a paged copy pick record and drag from its captured pose across a preview change. This covers the 200/201 boundary for solver-admissible documents.

Added a language-neutral cross-kind paging fixture and Rust test with an independently enumerated oracle. The fixture has 203 waiting copies across two kinds and verifies that the final page contains all copies of the second kind. JavaScript enumeration agrees; the Python oracle was extended but the repository pinned Python is unavailable. Focused Rust tests were requested.

The solver rejects more than 20,000 instances. Larger authored documents remain restricted to the first 20,000 in scene paging, artifact selection topology and keyboard stepping. The topology API currently receives document/config only, not the current page or preview; removing the scene cap alone would expose unselectable objects. Mounted pointer, hover and active-solver verification remains outstanding.
