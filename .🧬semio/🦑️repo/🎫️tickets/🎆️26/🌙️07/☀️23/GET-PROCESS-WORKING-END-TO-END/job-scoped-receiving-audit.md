# Job scoped receiving compile repair

The matrix source cut `dc472ab24eb7` failed twice in `job/🛬️receiving/🎟️state/🦀️.rs`: its scoped Source operation handling referred to `OriginalReceivingOperation::ReceiveScoped`, but the original work enum had no such variant. The handler is a newer partial addition: it translates the scoped operation into the existing `ReceiveWithWork` callback inside the original decoder and invokes an optional observer on successful returned value with actual retained body progress and observed work. Direct unscoped dispatch rejects this operation.

Added the matching variant to `🎟️work/🦀️.rs` with the exact callback types required by that handler, and included it in `is_typed` so the existing Source scope retains its output. Existing decoder, Source, work and retirement recipients are unchanged. Inspection found no other exhaustive operation matches in the Job module; existing context call sites continue using their current variants. No new behavior fixture was added for this incomplete, previously unconstructible operation; its scoped execution and observation have not yet been exercised as a feature.

`repo limits` reports the receiving crate within limits. The compile itself awaits the next actual matrix recapture; no heavy duplicate build was started. Source inspection `20261220T071821073Z-74745-2w2o91`; edit `20261220T071832312Z-75013-2v1d5n`.
