# Kernel façade exports

The 8137920 WASM release log reports E0422 and E0433 at document runtime line 317: the framework kernel module does not expose BackboneEffectOrigin or BackboneEffectDisposition. The host producer crate compiles and owns both types; the framework façade explicitly reexports kernel symbols and omitted both. This is target-independent, not a WASM conditional or missing mirror. The live façade now directly reexports both producer types, retaining type identity, the existing decimal wire representation and the disposition provenance. The pinned build cannot include the subsequent live edit; a fresh source cut is required.

The original producer and consumers were inspected, and the explicit reexport was checked in source. No duplicate compiler build was started; compilation and WASM verification remain pending in the next production cut.
