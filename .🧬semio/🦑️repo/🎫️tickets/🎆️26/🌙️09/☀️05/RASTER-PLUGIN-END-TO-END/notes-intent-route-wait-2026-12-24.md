# 🚦️ Open: intent and response routes do not wait for a command in admission (raster-colour, 2026-12-24)

**Open until the build after 23:00.** The action route makes a different action wait while one is pending (`action-ingress` lane). The intent and response-action routes call `prepare_original_typed_action` with only the shared command lease, whose holder is the caller, not the command. Within the few admission turns of a command, an intent of the same caller reaches the same typed source; with `refused-command-followup` it retires the unfinished command (before, the plugin trapped). A long import is not affected: after admission it no longer lives in the source.

## Patch (`intent-waits-for-admission-on-l2n.patch`, sha256 starts `92cebca1`; build after 23:00)
An intent or response action waits while an action is pending; an action waits while the source holds an intent's command. The flag clears with the source. **Open stays until it is compiled and run:** the law is a source anchor only; the behavioural law (intent during the admission turns, both take effect in order) is not written.
