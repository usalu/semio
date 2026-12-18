# Dependency publication retry

Ordinary build `20261217T094136795Z-33779-78ixt9` verified a 7,384-task CAD plan and exited 1 before Rust compilation. Its dependency repair had changed 116 bindings. Native relative traversal refused a changed directory descriptor while reaching the private `window-kits/node_modules` endpoint. The traversal checks both retained identities before invoking the directory body, so this exact failure preceded the affected endpoint's mutation. The run marked its transition unresolved because the marker was set before the read-only work.

The dependency publisher now marks a transition immediately before an accepted preservation or binding write. A canonical existing link and a refused descriptor check leave the marker clear. The existing bounded retry policy already includes this descriptor refusal and requires a fresh observation. Any failure after a write has been invoked retains the unresolved marker until the result is validated and the accepted state updates.

The real Bun runner passed six targeted tests. Three language-neutral endpoint cases matched an independent SQLite decision. Native fixtures verified replay after an interruption and proved that a changed open descriptor refuses before entering the body, while a re-observation accepts the new unchanged descriptor. The existing retry policy also matched its Python oracle.

The retained `.pfefeae0d` capsule was left in place. Its original payload identity, hashed intent and hashed receipt were checked in the failure audit. Fresh ordinary build `20261217T101135900Z-61416-ud6kqj` is exercising the new source through the normal owner. Its result is pending.
