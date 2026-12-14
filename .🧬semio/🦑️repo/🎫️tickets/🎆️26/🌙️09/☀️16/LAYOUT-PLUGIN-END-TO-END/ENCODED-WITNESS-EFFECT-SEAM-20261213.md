# Encoded Witness Effect Seam

Added turn-effects/🧪️tests/v25-witness-route.test.ts. It independently constructs the real 30-byte little-endian typed-page header and witness body, decodes the exact token with the production decoder, routes it through ReservationTurnEffects with an actual ReservationSession and v25 owner, and expects rejection, zero guest polls and no page in the reserved receiver after matching start and posted reply. An ordinary terminal page control must return one ACK. A second isolated escrow law uses the same decoded bytes and checks foreign-child refusal and pre-start/pre-post invisibility before matching posted birth. This second law does not enable or claim v26 negotiation or guest delivery.

The production router never receives the child argument: reconcileUiPatches holds the actual child and calls routeTurnEffects(value, publication, receiveReply). To route a future negotiated page safely the exact originating child and current lease/client must be passed or equivalently authenticated at that boundary, the page must be held without an ACK while the action result is posted, then offered outside the turn lane, and its exact guest ACK confirmed. Existing escrow can hold a decoded pre-start page against a reserved child's capacity and release visibility only after its exact operation and immutable birth are posted. It cannot alone establish v26 negotiation or prove guest ownership/retirement.

No production route or version gate changed. Repeated repo tools exec and repo MCP test-file attempts failed before test execution with Repository runtime registry handoff refused; automatic reinstall was already in progress. Thus the new tests have not run, and neither red nor green execution is claimed.

## Enrolled frontend follow-up

The fleet-enrolled native repo frontend successfully ran node --version (v24.15.0, run 20261213T063149340Z-14369-it33l0), but the same frontend refused both bun --version and the Bun test invocation with Repository runtime registry handoff refused. Vitest was refused as well. The Bun tests remain unexecuted; no red/green claim is made.

A complete child-identity change must include reconcileUiPatches forwarding its actual child and owner assertion to the effect router; the direct document-backbone control-mode call also needs explicit handling and must continue to reject unadmitted witness pages. A future admitted route must bind child, session, lease and client at invocation and recheck them at delivery and ACK boundaries, never substitute whatever session.child happens to contain later. Escrow remains a bounded provisional holder: matching operation and immutable birth after the posted action result makes it visible, but its early capacity check alone does not establish a page's issuing action.

## Verification after binding restoration

After the managed dependency binding was restored, enrolled repo Bun run 20261213T063758526Z-16922-ez9olm passed the encoded v25 effect seam and escrow suite: 13 tests, 77 assertions. The tests verify fail-closed routing and isolated escrow behavior; they do not enable or prove a live v26 guest.
