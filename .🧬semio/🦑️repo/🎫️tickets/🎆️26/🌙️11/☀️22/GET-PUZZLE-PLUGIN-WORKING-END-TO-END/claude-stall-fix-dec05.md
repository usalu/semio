# Command ingress partial-lend stall fix

## Root cause
`resume_lane` in `command-ingress-turn` took `allow_empty = command_page.is_some()`. A turn with no incoming page and an empty live lane (every poll after the last import page) ran `settle_step` on the live slot. `settle_step` of an unwritten, partially lent slot cancels the preissued home/donor/metadata captures and clears the donor address, so the lend restarted from zero. Under a small same-Source grant (64,000 items; a few paid items per turn) each page-bearing turn re-paid the claims and each pageless turn cancelled them: Work was consumed with no durable progress, and close could not finish. Line 99 already settles every written return, so the pageless settle only ever acted on a partial lend.

## Fix
`⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs`: the pageless empty branch returns `Ok(false)` without settling. The partial lend keeps its claims; close (`close_all_command_ingress_step`/`retire_command_slot`) and cancellation still settle through the retirement path (cancel the preissued captures), so close stays payable.

## Tests
- Native: `empty_ingress_eventually_lends_under_a_small_same_source_grant` (existing) plus new `pageless_turns_never_cancel_a_partial_ingress_lend` (alternating page/pageless turns, 2-item grant, then paid cleanup to terminal-empty).
- Language-agnostic model: `claude-stall-lane-law.py` (passes; shows cancel-on-pageless never acquires, durable progress does).
- Runner: `claude-stall-test.sh <filter>` (direct pinned toolchain cargo; `repo tools exec cargo` refused default compiler ingress here).

## Withdrawal versus pageless poll
`drive_command_ingress` receives only `command_page: &mut Option<(CommandPageCursor, FixedCommandPage)>` (poll-kernel-turn). `None` is the single encoding of both "no page this turn" and any host withdrawal; the media-ingress branch also passes a literal `&mut None`. No retraction event, Source operation status or ingress state exists at the `resume_lane` call site that separates the two (grep for withdraw/retract in the reactor and actor modules finds none outside docs). The only distinguishable cancellation is instance close (`close_instances`, `cancel_for_close`, `close_command_ingress_step`), which already settles and frees the claims promptly. Hence `withdrawn_empty_page_cancels_the_partial_ingress_loan` is kept as the renamed `withdrawn_empty_page_keeps_the_partial_ingress_loan_until_close`: a pageless poll must keep durable progress, and close or cancellation releases the stock.
