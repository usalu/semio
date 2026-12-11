# WGPU Extension Splice

The four splice tests failed while constructing records because the UI value arena had no registered Source. Each test now opens the existing serialized Source-owned `UiArenaFixture`, and the ProgramBridge package declares its testkit dev-dependency. The splice assertions and production validation are unchanged.

The dependency path and four fixture insertions were checked. The consolidated native test run is delegated to the coordinating agent; no build was run here.
