# Tiers kept clash schema

The live tiers TypeScript and Rust consumers both read KeptClashPolicy.const.olderLocalEdit, but its schema definition was missing, so importing the module failed. Both existing language tests explicitly specify on-top. The closed fixture schema also omitted the existing kept-clash, kept-edit, and replay vectors. Added the authored policy and closed schemas for those existing vectors, with no change to publication authority or verdict logic.

The focused clash run was red before the repair (20261220T191942398Z-65924-gmfxlj). Afterward the acceptance and successor harnesses passed 26 tests (20261220T192041869Z-67290-gvwfal); fixture validation passed (20261220T192041870Z-67291-h7hnhu), all 12 clash tests passed (20261220T192041870Z-67289-lcetui), and the independent Python/jsonschema oracle passed (20261220T192050093Z-67481-1df2dl).
