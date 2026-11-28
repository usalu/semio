# 🔎️ plugin.command-cursor-mismatch on a Cold `s.note.note` Create

## Symptom

After the double-free fix, the note open runs 770 s and then the command acknowledgement fails:

```
plugin.command-cursor-mismatch: ingress status does not identify the exact retained host owner: pageIndex is 0, the retained owner's is 1
guest answered CommandPending(CommandPageCursor { owner: 1, generation: 1, command_index: 0, command_count: 1, instance: 0, seq: 1, kind: 7, page_index: 0, page_count: 1, ... })
```

## Where it is raised

`🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🚚️batch-driver-behavior/🦀️.rs`
- `observe` mapped `CommandPending` and `CommandComplete` both to `CursorShape::Terminal`.
- `validate_cursor` then required `page_index == self.page_index + remaining_pages`. Here that is 0 + 1 = 1, because the single page has not been accepted yet.

## Root cause: two meanings of `CommandPending`

- **Host:** `CommandPending` was terminal-only, meaning every page has been accepted and the command is still running.
- **Guest:** there are two emitters.
  - `command_ingress_while_owned` (`⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🦀️.rs`) turns an `Idle` turn with a live owner into `CommandPending(owner_cursor)`. That cursor is unadvanced: it names the held page that has not been accepted yet. The guest law `⚛️reactor/🧪️tests/🔬️command-ingress-terminal` pins this behaviour.
  - `exchange_generic` (`⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs`) emits `CommandPending(advance_command_cursor(cursor))`, which is the terminal cursor.

Which of the two the host sees depends on whether the exchange finished within the turn. The cold note open hits the held-page form.

## Fix

The host now treats `CommandPending` as its own `CursorShape::Pending`. The status is accepted either at the held page (`self.page_index`) or at the terminal (`page_index + remaining_pages`). In both cases it only makes the host wait (`waiting = true`) and releases no page. `CommandComplete` stays terminal-only. The `validate_cursor` docs state the contract.

- `🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs` (`CursorShape::Pending`)
- `🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🚚️batch-driver-behavior/🦀️.rs`

## Test

`command_pending_is_accepted_at_the_held_page_and_at_the_terminal_and_releases_nothing` in `🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🔬️extension-activation/🦀️.rs`:
- `CommandPending` at the held page waits, offers no page and keeps the page retained (`remaining_bytes` unchanged).
- `CommandPending` at the terminal waits.
- `CommandPending` beyond the terminal is refused.
- `CommandComplete` at the held page of a two-page command is refused.

Result: 5 of 5 driver tests pass (`repo cargo -- test --manifest-path …/🪪️identity/📦️packages/🦀️rust/Cargo.toml`). `semio-framework-kernel-identity` is not a workspace member, so `-p` refuses it.

## Open

`Backpressure` deliberately stays page-shaped, so the page is resent.
