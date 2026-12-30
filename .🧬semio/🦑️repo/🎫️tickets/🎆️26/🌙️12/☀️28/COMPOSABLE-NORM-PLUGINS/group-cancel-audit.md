# Group unload cancellation audit

ShellHost records retired group entries during unload but clears the pending set and skips discovery when the group signal is aborted (plugin-lifecycle/🟦️.ts:211–225, 242–248). Group unload does not pass the retired program to the manual retention callback (reload-and-extension-callbacks/🟦️.ts:413–415). When a provider lists a stable URL without tags, a partially unloaded plugin can therefore lose the tag supplied by its loaded manifest and disappear from its group after cancellation.

Deterministic regression: provide two loaded tagged Norm/stdio plugins with a provider listing their stable URLs but omitting tags; abort after the first successful group unload; assert the retired entry remains selectable for group reload. Existing group-entries.test.ts covers metadata merging but not this lifecycle cancellation. Open document owners are included in the group protection set (plugin-lifecycle/🟦️.ts:148–156). This is a source audit; no runtime test was run.

## Fix and verification

Completed group retirements enter the existing pending metadata queue and trigger an independent source discovery even if the group was cancelled or a refresh was already running. A source change or removal still fences the pending entries, and discovery retains metadata only when the source URL matches. If discovery fails, pending entries remain available for a later refresh.

The focused group-entries Bun suite passed 14 tests and 35 assertions, including a neutral JSON fixture, cancellation settlement, removed entry and source fencing, plus a SQLite queue oracle. The typecheck remained queued for host capacity and was cancelled without running.

## Immediate publication

Retirements with a matching URL in the current cached provider listing now publish to retained group metadata immediately; unconfirmed entries remain queued for later discovery. Source replacement and removal still fence publication, while explicit provider metadata remains authoritative. Removed the now-unused discovery argument. The focused Bun suite passed 15 tests and 42 assertions, including a held refresh and missing, changed, and stale source cases.
