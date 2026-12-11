# Native Norm compliance report JSON

The DIN 4108 native suite initially stopped in the shared compliance crate. Its eight report structures declared camel-case wire names through Serde but omitted the equivalent declaration for the first-party encoder and decoder. They now expose the same member casing through both codecs. The existing language-neutral check-report fixture now tests production JSON encoding and strict decoding alongside the Serde comparison. The targeted native suite is awaiting admission.

The first ISO editor run exposed a missing catalogue case-creation function after the panel split. The shared case editor again exports the action, which uses the existing reversible insert. A focused Rust import and call witness passed. The native ISO editor and IFC admission retry is pending. VDI scalar wrappers also shed two unused Serde casing annotations. [VDI wrapper derive](vdi3805-wrapper-derive-2026-12-11.md)
