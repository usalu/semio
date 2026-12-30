# Selected report text download

The selected Report view publishes a localized download row with the selected persisted report ID. The typed `downloadReport` command decodes that ID and resolves it again against its invocation snapshot; a missing ID is refused. It uses the retained exchange factory, bounded extent and host-only publication contract, and emits the existing `DownloadMediaExport` effect as UTF-8 `report.txt`.

The text consists of the authored title followed by sections in order, each heading, body and bullet in order, preserving their embedded newlines, punctuation and Unicode. It does not derive content from the clipped UI projection or retained window configuration.

The neutral `download.json` fixture and Rust regression cover full text bytes, action target, missing report, decoder and command wire round-trip. Node and Bun/Ajv independently validated the fixture and expected UTF-8 text. Rust compilation, Rust regressions and full retained publication/host download execution remain unverified because the exact release build is running; execute the targeted tests after that cut finishes.
