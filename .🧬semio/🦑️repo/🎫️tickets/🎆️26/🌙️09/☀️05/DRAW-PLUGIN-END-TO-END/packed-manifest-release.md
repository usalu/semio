# Packed manifest in releases

The release packer now writes an empty packed-site manifest when its input has none, using the same schema and serialization function as the existing packed-site writer. An existing input manifest is copied byte-for-byte. The manifest is listed in the release inventory and included among offline start files. Existing core compression and rewrite behavior is unchanged.

The new neutral release fixture checks both absence and a real nonempty declaration with third-party Ajv against the packed-site JSON schema, verifies preservation, and checks offline-start enrollment. The release and offline suites pass 7 tests; the packed writer and loader suite passes 20 tests. The previously staged candidate was not changed and no new preview pack was started.
