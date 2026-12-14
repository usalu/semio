# Native Role Intent Handoff

## Existing ownership

Winit observes a native input through `NativeFrameEventIssuer`. A live issuer is reused while input is coalesced; it is not a new identity for every raw event. `RuntimeDispatchSource::admit` borrows the actual caller Source before the queue drains a page. `RuntimeDispatchCursor` retains that loan and the checked-out event throughout `RuntimeDispatchReturn`; its selected discrete generation distinguishes items of that page. It does not by itself grant a distinct Source to each event.

The actual role decisions occur in `ShellShortcut::SurfaceRole` and `handle_shell_hit`'s role control. Focused Enter/Space and explicit accessibility activation can reach the same hit. These handlers currently execute `switch_to_session_role` directly and return only unit/bool.

## Proposed typed return

Introduce a single domain role-selection result in the existing Shell action owner, carrying the requested `AppRole` and no fabricated Source identity. Thread that result through the existing keyboard, pointer, and accessibility handler returns into `dispatch_normalized_event`; retain the existing consumed/error distinctions for all other inputs. Role target selection and publication must not happen inside the async handler on the new route.

When the handler's future returns a role result, `RuntimeDispatchReturn::run` must synchronously attach it to the same owned cursor, before any later await or completion handoff. Require the exact in-flight event to be discrete, with its source loan and input generation still present. The role value, event and loan must remain together if the future or return transfer is cancelled. `RuntimeDispatchReturn::Drop` must hand back the same owner rather than dropping a completed intent or inventing a replacement event.

## Paid admission and transfer

In `RuntimeApply::ResumeDispatch`, before returning the interaction or retiring the in-flight event, validate the cursor's actual Source against the incoming `StepContext`. Resolve and bind the selected role to the current app instance, document binding, manifest target and relevant generations. Admit a child `OriginalCallerSourceLoan` from that validated parent using `cx.original_source_parent()?.admit_loan`; preserve the exact intent and any partially admitted loan across denial or error. Do not claim a role operation merely because another event shares the same coalesced issuer or because a later redraw has the same presentation generation.

Only after paid admission, move the intent and child loan together into the actual closing-session owner. Its poll, refusal and cancellation paths must keep both, and return the child through its original parent before the page Source can close. The existing `close_returned_interaction_step`, cursor close and close-session census need matching cancellation handling. The funded ACK adapter requires a genuine same-scope Work effect; later per-turn scope changes require a validated continuation handoff, not a copied operation number.

## Required verification

Use actual shortcut, hit-test and accessibility dispatch; check role intent carries the selected event generation while an adjacent coalesced pointer and another discrete input do not acquire it. Deny child admission at zero grant and with a foreign Source without losing the intent, interaction or page. Cancel before decision, after decision and during child return; prove the actual Source stays retained until paid terminal close. Check non-role keyboard, pointer and accessibility behavior and existing direct-role behavior separately. Mount role publication only once this complete chain and exact closure are verified.
