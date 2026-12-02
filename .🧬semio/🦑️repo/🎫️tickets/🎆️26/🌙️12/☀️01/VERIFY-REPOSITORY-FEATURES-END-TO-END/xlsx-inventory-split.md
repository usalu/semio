# XLSX Inventory Split

Moved the sheet and shared-string read-only inventories and their shared QName/path helpers from canonical mutation planning to the existing base-inferences dependency. Typed mutation planners, diff and inverse logic remain in place. The original worksheet relationship and error-handling logic was moved unchanged, retaining logical order and physical child offsets. Existing structural language-neutral fixtures remain unchanged.

Focused repo limits reported 3875/4000 active mutation lines and no exceeded limit. Tree-sitter parsed both files. Pinned nightly rustc compiled the actual extracted module against lightweight interface stubs; tests passed for interspersed physical children, logical order, qualified names, relationship id and invalid sheetId refusal. This stub harness does not prove a full dependency-graph build; no competing Cargo build was started under the memory guard.
