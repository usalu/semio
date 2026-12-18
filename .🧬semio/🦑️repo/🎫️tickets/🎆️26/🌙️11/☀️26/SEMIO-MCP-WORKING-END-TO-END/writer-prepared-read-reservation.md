# Writer Prepared Read Reservation

The ephemeral prepared-root owner now offers read_reservation_demand and reserve_read_original. An admitted reservation uses the exact prepared Arc, the given existing snapshot registry, and returns both the tracked read and its charged copy progress. Insufficient item, byte, or depth grant leaves the registry unchanged. A reservation is only a read and is not a publication receipt or authority to infer a committed effect.

The native focused test uses the portable two-value fixture to check denied funding, exact pointer identity, independence from a later root, and cancellation returning the read to its issuer. Bun independently parsed the fixture successfully. The native test was not run: native compilation is deferred, and the pinned nightly has no rustfmt component, so the attempted parse/check was unavailable.

This is the lower primitive only. The publication still needs an explicitly requested WindowTransient pin owned by its operation, capture during the atomic commit with added demand, exact address/invocation/U64 binding, and bounded cancellation and post-ack retirement. No caller may treat this reservation as proof of publication. No existing publication path requests or exposes it yet.

## Commit integration

TransientStore now has an optional advance_publish_one_with_read path. The commit demand includes the reservation and erased-read transfer; admission reserves the exact prepared root in the store registry, checks the consumed prepared root has the same address, and fills the operation slot only in the turn that publishes the matching generation receipt. Cancellation before publication fills no slot. The ordinary store path does not request a read.

Both mounted WindowTransient producer branches request the pin. The retained typed publication owns it and exposes a borrowed committed_read only while its original accepted receipt remains present, carrying the original operation ID, window instance and kind, document generation, exact before and after u64 receipt, and erased snapshot. Its close path hands the read through controlled retirement and the existing registry return pump. This internal object is not an authenticated public receipt. Invocation identity is not present in the captured Operation or ActionMeta; binding it to an authenticated recipient remains unresolved.

A native store law was added for cancellation, insufficient commit funding, identity at commit, and a later independent root. It has not been compiled or run. Rust nightly AST parsing passed for all five changed Rust sources; this is syntax validation only. The portable fixture parsed with Bun. No native build was started.

## Mounted action association

The receiving UI action origin is now passed into the typed intent entry point, retained with a funded and original-continuation-checked binding in OriginalTypedCommandSource, and copied into the same PendingLatestWinsCommand and mounted operation. Re-entry with a different origin is refused. Non-UI and direct-emission operations have no such origin. The original source clears the binding when it is returned.

MountedTypedCommandFullOperation.mounted_window_committed_read borrows an accepted pin and its retained activation generation and action sequence only when operation ID, window instance, kind and document generation agree with the captured WindowTransient authority. This is an internal association, not an authenticated outbox receipt: the receiving endpoint must authenticate and match the host action origin. No invocation string is manufactured.

The modified core sources pass nightly Rust AST parsing. Native typechecking and the new native store law remain unrun; the adjacent browser origin fixture passed four tests and seventeen assertions with Ajv validation according to its owner.

The existing typed-source native custody law now also asserts that the retained action sequence preserves u64::MAX and refuses a changed sequence under the same source. This test is authored but unrun pending native capacity.

## Writer typed projection and receiving boundary

WindowTransientCommittedRead now keeps its constructor and fields private, exposes immutable operation, exact window identity, document generation and original receipt accessors, and permits a typed state borrow only for the matching registered window kind. Writer committed_selection borrows the actual optional selection from that exact state; a cleared selection is distinct from a wrong owner. The mounted operation continues to retain the host origin beside the publication until acknowledgement or retirement. This is a native in-process projection, not a page or authenticated browser result.

The existing native window retirement law now requests a pin and asserts no prepublication projection, exact accepted operation/window/kind/state/generation, and no projection after acknowledgement. It is authored but unrun. Rust AST syntax checks passed for the touched projection and test sources; no native build ran.

The existing browser witness receiver accepts app-command only and requires a negotiated exact child and original operation-start. UI intent currently has no negotiated subscriber, native selection page, or authenticated operation-start handoff. No generic acknowledgement or public receipt path was opened. A future page producer must copy the Writer projection while the same publication remains held, preserve the original u64 values, and give the browser receiver an exact origin and operation to match under the active child before acknowledgement.

## Selection page source and request demand

The Writer window owner now projects an optional text selection through the existing erased publication from the accepted pinned root. A closed schema specifies a distinct window-transient-text-selection page, with canonical full-width unsigned decimal values, operation and operation generation, mounted action origin, nonzero guest instance, exact window identity and generation transition. The mounted operation can admit a bounded paid borrowed WindowSelectionPageSource; PublicationWire can encode that source without copying the pinned root. Source construction fails closed for unrepresentable or oversized identities, missing origin, unsupported owners, or a generation transition other than one committed step. This is a framing source only: it is not scheduled to a result lane, delivered to a browser, or acknowledged.

The BrowserActorAction request schema and parser now accept a separate windowSelectionReceipt version 1 demand for either UI intent or app command; it does not reuse commitWitness. The active worker rejects this demand before invoking the guest until negotiation and the selection page/ACK path exist. The production selection-page parser checks closed shape, canonical u64 and consecutive generation but makes no authentication claim. Seven focused Bun tests with 66 assertions passed across selection schema/parser and witness-demand parity; Ajv supplies the independent schema implementation. The native source and projection tests remain uncompiled and unrun; Rust AST parsing passed.

The exact browser consumer remains absent: verified-child negotiation currently names document commit witness at channel 26, whereas the active action channel is 25, and there is no authored selection capability or mounted app-command origin/start binding. UI-intent origin and command origin cannot be equated. Selection receipt acceptance must use a distinct negotiated owner and exact operation-start/token, window roster, action and child identity, and retain the page through a matched ACK. Parsing, a synthetic capability, or paint must never stand in for these boundaries.

## Verified-child capability declarations

The semantic PackageDescriptor schema now owns two independent optional bounded capability arrays, windowSelectionReceipts and pickerCustodyReceipts. Each row is closed and binds version 1 to an exact app, window kind and action. PluginBuilder has separate authoring methods; before registry commit it validates uniqueness, bounded names, declared app and that the resolved window offers the action. The descriptor emitter carries only authored rows and leaves extension descriptors empty. No production component advertises either capability yet.

The execution-target lease reads these rows from the digest-bound descriptor only after the actual child describe response matches the staged canonical bytes. Its distinct window-selection and Picker matchers require the exact verified live child, current lease, bound app and matching window/action; drop clears both. No global channel pin was changed and no document commit-witness permission was reused. The worker continues refusing selection requests until a real page/ACK consumer exists.

Focused Bun suites passed nine tests and 79 assertions, including independent Ajv checks and refusal for an unverified or retired child. Positive negotiation through an actual described child and native compile remain untested; six descriptor/builder Rust files passed AST parsing.


## Typed result lane cross-check

The native page encoder serializes Diagnostic as 15, reserves EphemeralWrite 16 for a census lane that is never a page, serializes CommitWitness as 17 and HostCancel as 18. The TypeScript decoder previously called 16 CommitWitness and rejected all tags above 16, so native witness and cancellation pages could not reach their owners. The decoder now accepts the native page tags, rejects 16 and unknown tags, and continues to reserve witness ACKs for the authenticated witness receiver and cancellation ACKs for its registered owner. A language-neutral fixture and JSON Schema are consumed by the focused TypeScript/Ajv test and the Rust lane unit test. The Bun test passed one test with eight assertions; the Rust source passed the pinned nightly parser, but its unit test was not compiled.

Selection receipt transport is not yet enabled: the browser request is still refused, and no component advertises the capability. The generic command metadata currently admits only the existing zero-metadata path, with commit-witness negotiation hard-disabled; a mounted origin alone is identity, not proof that a selection page was requested and negotiated. The native accepted-root page source is not yet scheduled as a distinct typed-operation lane or acknowledged by a selection-specific authenticated receiver. The Picker owner currently edits the shared session, action-dispatch and turn-effects integration.

The typed-operation vocabulary now reserves WindowSelection tag 19 in both Rust and TypeScript. Generic acknowledgement refuses that lane, just as it refuses the independently owned commit-witness lane. No producer emits this tag yet and no selection recipient is registered. The expanded fixture covers 15 through 20, and the focused turn-result suites pass five tests with 22 assertions. The native source parses with the pinned nightly compiler; type checking and native unit execution remain outstanding.

The retained pending-page framing owner also recognizes a WindowSelection intent and borrows the existing selection source for its wire encoder. This is not a scheduling or delivery claim: an authorized mounted operation must still schedule the page while its accepted pin is retained, charge the source projection, and wait for its exact authenticated ACK before retiring that owner. The framing source passed syntax parsing only.


## Funded selection publication phase

The mounted operation now retains a private, source-identity-bound selection demand and reserves its selection page before the ordinary accepted WindowTransient result, so the accepted read pin is still held. Pending-page framing rebuilds the selection source from that pin and the original operation, window and mounted origin, charges its scalar projection for each framed turn, and refuses mismatched or unrepresentable source state. The generic native ACK path also refuses selection pages. The ordinary store receipt remains behind the selection page and therefore cannot retire the pin first.

This remains a closed native seam: no negotiated browser demand reaches the private admission, and there is no authenticated selection ACK transport or receiver yet. It does not claim delivery, and no component advertises the capability. The three changed Rust production files pass pinned-nightly syntax parsing; they have not been typechecked or run in a native build. Native typechecking is required for borrow-splitting, accounting and cross-crate visibility before this phase can be accepted.


## Demand and selection ACK custody

Generic action metadata now has independently negotiated bits 1 (commit witness), 2 (window selection) and 4 (Picker custody); all receipt bits remain disabled on ingress until their receivers exist. For selection, the retained exchange carries the demand through a native descriptor check on exact plugin/app/window kind/action and the same mounted action origin, through the original typed command and pending operation into the paid page phase. Picker is only reserved in the exchange and has no downstream handoff.

Native selection ACK custody is separate from ordinary and witness ACKs. It checks the current live instance, exact operation and page token, original birth and mounted origin, retains a paid request, applies it on the operation source, and retains the settled receipt until an exact release. Runtime/app/member forwarding and job scheduling are present; no external control transport is yet connected. Retirement can close the retained ACK on cancellation. A browser-side receiver independently binds the verified child and descriptor action, exact window, action origin, native operation start and page token. It can hold a bounded page before the start arrives but cannot expose it until the start matches; it returns a receipt only after the supplied native ACK confirmation succeeds and the child/lease are still live. The receiver is not yet attached to the dispatch or turn route. Its focused Bun/Ajv test passes 17 assertions including stale child, wrong window, wrong origin, wrong start, retry and failed ACK.

Browser instance zero is valid: guest activation requests 0 and checks the captured lifetime against that exact request. The schema/parser and native projection now admit zero; the future receiver still requires exact instance equality. Native changes have been syntax-parsed, not typechecked or exercised in a native build. No receipt capability is advertised and neither request is enabled.
