# Unicode default full case-fold source

The PDF search currently uses per-character lowercase. Full case folding also covers expansions such as German sharp S, Greek final sigma and ligatures. The framework's shaping data already pins Unicode 16.0.0, so the detached table uses that same edition. It selects common and full mappings and uses the default non-Turkic behavior. [Unicode 16 case-fold data](https://www.unicode.org/Public/16.0.0/ucd/CaseFolding.txt) · [Unicode data license](https://www.unicode.org/license.txt)

The [binary format and receipt](pdf-unicode-fold-table.schema.json) specify an editioned, sorted fixed-width record. The pinned source digest is `6f1f9c588eb4a5c718d9e8f93b782685e5c7fec872cf05e8e6878053599e09bb`. The output is 24,924 bytes across 1,557 ordered mappings, with SHA-256 `f75ec0401c4765838cad1a25a1d0a43eedaee80f103f396b343b3637198218f2`. No external runtime library is needed.

AJV accepted the receipt, the Node lookup passed its controls and the independent Python reader matched every packed row to its upstream source. Python's standard casefold implementation agreed with nine portable example strings. The Rust lookup and fixture passed pinned zero-codegen type checking. Its native executable test has not run.

This table stays ticket-local. The working PDF source still needs a shared Unicode data owner and a tested offset policy before it applies the full mappings. The narrow Find and Replace repair separately prevents matching part of an expanded source character.
