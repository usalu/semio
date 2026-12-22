# Layout Drawing owned receiving

`LayoutDrawingMember` now derives the same typed original owned receiving contract as the snapshot fields containing it. Its actual child handle already implements `DslOwnedReceivingField` for the unit marker’s `Send + 'static` bound. A focused trait-bound test checks the member contract. The source parses with the pinned Rust formatter; native compilation and the test were not run while the active build holds the compiler. Peers m02, m10 and m21 had the earlier member source without this derive.
