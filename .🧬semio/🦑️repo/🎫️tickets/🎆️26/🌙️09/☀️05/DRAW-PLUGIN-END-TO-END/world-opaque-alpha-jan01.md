# World3d opaque alpha linkage

The GLB surface referenced a missing module for OPAQUE alpha during instance fades. The parser identifies default and explicit OPAQUE material definitions; the restored module records those source material identities without altering them. For a faded clone it uses the instance opacity as the output alpha after texture and vertex alpha are applied, while chaining the existing shader hook and preserving its program cache identity. Non-OPAQUE materials retain their authored alpha.

The focused test first failed at module resolution and then passed (run 20270101T192154524Z-44572-xsbdeh). It verifies ignored authored opacity, shader hook composition and non-OPAQUE behavior.
