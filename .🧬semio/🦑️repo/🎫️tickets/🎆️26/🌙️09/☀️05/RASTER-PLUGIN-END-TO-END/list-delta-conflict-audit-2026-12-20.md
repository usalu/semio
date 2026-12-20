# List Delta Conflict Audit

The captured `ce5ff20d74ef` WASI compiler stream reports five E0119 errors: CollectionFoldersDelta, CollectionEntriesDelta, SpaceUsersDelta, SpaceCollectionsDelta, and SpaceExtensionsDelta. The diagnostics trace both implementations to the `list_delta!` macro's `@native_types` expansion in the list-delta owner, at captured source lines 653 and 673. Thus the failure is shared by the two actual compiled space owners, not five independently authored implementations. The live macro changed during this audit and now shows one implementation; its build remains unverified.

Puzzle 2D and 5D's type-specific `RetainedKeyBytes` implementations concern a different trait and cannot themselves conflict with these `ListDeltaView` implementations. This does not rule out unrelated failures later in the build. No compiler was launched.
