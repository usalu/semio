# Cargo lock routing audit

`repo dependencies lock --scope <owner>` invokes `RefreshLockScript` and `prepareJavascriptDependencies`; it refreshes the Bun lock and does not provide a hub Cargo scope or offline option. See `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/⌨️commands/🟦️.ts`.

The managed Cargo ingress supports `repo cargo --store=shared --configuration=release -- update --workspace --offline --manifest-path '🌎️hub/Cargo.toml'`. The light Cargo capacity test explicitly includes this offline workspace update shape in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🪶️light-cargo/🟦️.ts`. This audit did not execute a lock writer.

The native preparation implementation runs workspace update followed by locked fetch; its rendered update does not specify offline. See `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts:160`.
