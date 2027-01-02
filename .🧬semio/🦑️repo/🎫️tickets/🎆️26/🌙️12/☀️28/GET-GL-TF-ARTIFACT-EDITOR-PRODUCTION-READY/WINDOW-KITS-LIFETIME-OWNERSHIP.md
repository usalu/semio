# Media export lifetime ownership

The frozen E0521 and source location are recorded in [the release diagnostic](WINDOW-KITS-RELEASE-DIAGNOSTIC.md). The current live `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🎬️media/🦀️.rs:100` no longer calls `ActionFactory::new` on the borrowed controller: it constructs `ActionId::try_v1` directly. `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎬️action/🦀️.rs:13–29` stores owned `UiText` fields and converts both `AsRef<str>` arguments to owned text, so no reference to the `MediaView` escapes. The result remains fallible and is attached to the same activate trigger with the resource arguments.

This was an existing peer repair; no product source or test was changed. No compile was run, so a fresh canonical build must confirm the complete crate and its downstream dependencies.
