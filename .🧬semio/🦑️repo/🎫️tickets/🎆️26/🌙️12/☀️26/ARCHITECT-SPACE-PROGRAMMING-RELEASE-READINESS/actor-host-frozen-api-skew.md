# Frozen actor-host API skew

The full guest compilation receipt `20261229T164829980Z-96681-gb5207` failed compiling `semio-plugin-actor-host` with ten errors. The captured callers require four arguments to `retained::pair`, `SharedRequestSender::matches_cancellation` and `cancellation_requested`, and `SharedRequestReceiver::belongs_to`; the captured retained implementation provides a three-argument pair and lacks those methods. The captured original-host also expects `OriginalRequest::Range` and `RetainedRegistryScope::cancel_receiver_bounded_demand`, absent from original-ingress.

The corresponding live retained and original-ingress definitions still show this API skew at review time. This is a cross-file actor-host ownership issue, not an owned validation producer failure. The Checks retained-publication owner was notified and owns repair. Static comparison only; no source changes or build were made for this review.
