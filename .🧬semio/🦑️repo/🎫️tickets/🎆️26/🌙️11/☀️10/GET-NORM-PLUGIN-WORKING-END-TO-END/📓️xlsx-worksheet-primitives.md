# XLSX worksheet primitives package

The live XLSX workspace declared worksheet-primitives and the inference facade reexported its five modules, but the package directory was missing in live and the 4c7b750dd703 and 81cb95ea09c6 retained cuts. The five implementations remained in their original inference-owned source directories. The restored package references those exact modules in place, retaining their mutual imports and dependencies; no implementation was copied or synthesized.

A physical scan found manifests for the other 58 XLSX workspace members. The new package's five source paths and three local dependency paths exist, its inherited dependencies are declared in the XLSX workspace, and the XLSX model manifest does not depend on the inference package. Cargo compilation, the workspace lock update and full selected-closure validation remain pending; no Cargo or lock mutation was run in this lane.
