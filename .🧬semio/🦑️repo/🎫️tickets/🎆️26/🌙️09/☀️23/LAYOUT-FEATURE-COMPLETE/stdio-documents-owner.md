# Stdio documents owner

The live hub workspace and shipped-fleet tests require the documents owner; its two crate manifests and sources were missing. Added a plugin assembly for the existing IDML app dispatch, artifact and editor/viewer registrations, plus the component entry and playground metadata. The current authored IDML contribution selects ports 6277 and 6377; the neutral owner-pair fixture was aligned and its test checks the split dispatch and registrations.

The focused IDML owner-pair tests pass (2 tests, 34 assertions). An independent @iarna/toml scan found no missing member manifests, workspace inherited dependencies or path manifests among 382 members and 558 workspace dependency entries. Cargo metadata and compilation were not run and the live lockfile was not changed.
