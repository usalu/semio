# Preserve unrelated Name draft on scalar no-op

Authenticated R264 browser red `20261229T225758359Z-44788-2ujf48`: type an unapplied Name and submit numerically equivalent IFC4.3 scalar `007` over `7`; history returns no event, but `showEdit(undefined)` calls `readField()` and silently resets Name. Exact ordinary package inventory `806d6faf1cc948349750c9263e567564fb311614b521963ffc37fc48bceb9f3c`.

Ticket-only `ifc-property-noop-name-overlay.ts` exports `source`; SHA-256 `c506b73ed40760d77a0b5ee5f069134582afeef5d20d69ef7a922e87433976de`. The precise property submission no-event branch refreshes controls without rereading an unrelated text field. Real property events retain the original showEdit path; explicit text-field behavior is unchanged.

R265 app pre `5a9f2bb62988e00cc2326242343b5f5124bfbba35cd6a16738e168ac86fcd81d` maps to `d2fe8e9734c049a14430af5e1ba62f78f1b718bcf484e61566e5dcebbf90ca9e`. Current R266 app pre `e07bc25dffeb038d9dc478e4e713ec64a517d3d7d9318451be343596e43cd5c4` maps to `7fcd6694f9bb10103c90b91acbfd619297ea0e484ddae12547e107a500c57f54`. No ordinary source was edited.

R266 virtual package `🗑️generated/property-noop-name-b` inventory `480cd5656492fee346c281879474c8777e42953b1accc2a12528303360109a6f`; strict `20261229T230105150Z-51618-gsiw0u`. Chromium `20261229T230118735Z-52082-lcgo73` passed 4 tests / 37 assertions including original no-op Name draft, changed scalar, byte-exact no-op export, actual Name commit, optional unset control, scalar-noop regression and draft-safe Undo. Focused case `ifc-noop-preserves-name-browser.test.ts`.
