# Rust framework package root: aa drift

Path: `🧰️framework/📦️packages/🦀️rust/🦀️.rs`.

| Version | SHA-256 |
| --- | --- |
| aa/06 pinned live base | `3be62d94e076bc9f44bf8f3d190db9a0475f9cb0e49303fda535c1171a0c2697` |
| Current live | `ed7ed4e671b1631ef917a546648db012ac1ddea8c58b2d2cb9e7aae81b67b3a4` |
| Reviewed overlay and verified aa/06 object | `aef03711a9e5ce24ce73aad9da68e64f6d939b5afe335d206971d10586b04b66` |
| Current NEXT | `e5e76cabd80e795a10ed3f3cfa095c7675c29930b76b4ef73953807a22e318fc` |
| Proposed reconciled bytes | `9141c2044617b8deb497950f8b04405097296d0cac6dbddbe7ad6c99ddf229cb` |

The aa manifest supplies the base digest; its exact base bytes can be independently verified in memory by removing `command_host_ingress_available, HostIngress, HostIngressAvailability, ` from each of the two current live `semio_framework_manifest_actions` re-exports. The resulting full-file digest is exactly the pinned base above. Compared with that verified base, the overlay only adds `help` to the **first** `semio_framework_manifest_app_surface` re-export; current live instead adds those three HostIngress exports to both actions re-exports. These changes are independent.

Exact current-live-to-proposed operation: after confirming the full current-live SHA above and exactly one occurrence of the first following fragment, replace it once:

```diff
-args_require_staged_form, gesture_modifiers, menu_bar, shortcuts,
+args_require_staged_form, gesture_modifiers, help, menu_bar, shortcuts,
```

The complete proposed file must hash to the proposed digest before use. This retains both live HostIngress re-exports. Do not copy the older aa object over live. The companion aa/06 object for `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🦀️.rs` declares `pub mod help` at its overlay lines 44–45, supporting the added re-export when that staged module is included; the current live module does not yet declare it. The exact combined closure and its normal checks must still verify the dependency. No source or stage was changed and no compilation was run.
