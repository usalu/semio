# Decoded DXF retirement prerequisite draft

Draft fragment 0df3229d4a97211e12bdd39dffd73fad441840e1c26b5495ac660ecf6d2f70bd derives the framework retirement protocol for Section, Path, Text, and Insert without changing the decoding schema. The staged Rust fixture exercises zero-grant refusal, independently owned paths, strings and inserts, per-step allocation receipts, and complete relinquishment. The fragment remains draft-only and the Rust test has not compiled or run.

AJV validation and Node UTF-8 count oracle passed run 20261230T161150176Z-98559-9b252q. Tree-sitter parsing and dependency path checks passed run 20261230T161225265Z-318-n4lwk7. These checks do not prove the Rust retirement behavior.

There is a further bounded-admission blocker: Vec<T>::retirement_ready scans its elements unless T::retirement_always_ready returns true. The current derive accepts always_ready but emits no implementation for that method. Fixed arrays, Option and String likewise do not advertise always-ready, so decoded sections and their points can be scanned before retirement starts. This draft must not be presented as complete bounded cancellation until that framework capability or an appropriate independently owned cursor is implemented and tested. Decoder and text traversal still need their own cursors.
