# XLSX Shared-String Reference Extraction

Moved the worksheet XML shared-string reference renumbering function from base-mutations canonical edit into the existing base vocabulary crate and imported it through the model's existing vocabulary reexport. The function body matches the captured original after the function/helper name substitutions; namespace handling, per-text-node parsing and errors are retained. The concurrent recalculation changes were not edited.

`repo limits` reported base-mutations at 3,970 / 4,000 active lines with zero crates over the limit, giving 30 lines of headroom at that check. Two isolated Rust tests passed using the moved production function and namespace helpers with minimal XML types, and an independent jsdom reference passed fragmented text and foreign-namespace checks. Full crate and Office/native builds were not run by this task.
