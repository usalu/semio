# 🧾️ Reload refused with "native construction exceeds original Job grant"

State on 25 December: not reproduced, cause not established, the only source change makes the refusal name its numbers.

## Browser (release trial site, grid3d, document 4 of the browser's saved documents)

Each row is cumulative in one document. Every reload opened the document; 32³ takes about 60 to 150 s.

| step | reload |
|---|---|
| resize to 16³ | opens |
| solve, Keep shown tiles (4,095 pins) | opens |
| resize to 32³ | opens |
| solve, Keep shown tiles (32,767 pins) | opens |
| resize to 4³ | refused by the editor ("cold mutation produced a refused semantic outcome"), document opens |
| export archive, import the same archive | opens (whether the import replaced anything was not checked) |

Then a generated 16³ `.txt` problem file with all 4,096 cells pinned was handed to Command ▸ Import. Whether it was applied is
unclear: the inspector afterwards showed the 4×3×4 example and an empty history while the view still drew the large grid.
No reload after that. This is the open candidate (`ReplaceContent` whose inverse holds the whole previous grid).

The only report of the message is `acceptance-grid3d.md` (written 00:20; the release copy was rebuilt around 01:32), "after the
session with 16³/32³ resizes and imports", console "a folder read-back could not be restored".

## Code reading

- The message has one origin: `🧰️framework/🔨️modules/🧵️job/🛬️receiving/🪙️budget/🦀️.rs:29`, `OriginalJobConstructionRecipient::grant_for`.
  One construction demand (copy, capacity, release, depth) is compared with the grant of that receiving step, not with what is left.
- That grant is, depending on the path, half the turn grant (`🔌️plugin/⚛️reactor/💼️jobs/🚪️io/🦀️.rs:85-93`), the whole turn grant, or the
  quoted scope grant of `with_native_receiving_exact*`. It is not derived from the declared document size anywhere on these paths.
- The message carries no quantity, so which demand exceeds which grant cannot be read from a console line.
- Browser turns that no Kernel funds are self-issued with 64 MiB copy/capacity/release (`🎭️actor/🎟️retained-turn/🟦️.ts:98`).
- Mutation receiving quotes exactly the next action's capacity (`💧️hydration/📥️mutation/🦀️.rs:68`); inside a batch a later action
  that does not fit returns without progress (`🎒️pack/🌱️value/🛬️decode/🫴️receiving/🦀️.rs`, `act`), so batching does not explain the message.

## Change made

`grant_for` now refuses with `native construction exceeds original Job grant: <quantity> demanded <n>, granted <m>` (same kind,
same prefix, same condition; what was being constructed is not known there). Cases for each quantity in
`🛬️receiving/🪙️budget/🧪️tests/🔣️.json`; the Rust test and the TypeScript law compare the text. No other code compares it.
The Rust test passed in tree2 (1 of 1, not run in the live tree). The TypeScript law was not run (`bun` is not on the path). State of the blocker: filed for the owners.

## Next step

With a core built from this change, import a full grid over a kept 32³ grid and reload. The refusal then names the quantity, and
the fix belongs where that grant is derived.
