# Actor Failure Downstream Audit

The frozen `42a63d97afca` fetch, recipient and poll failure-session sources matched the live files at audit time (SHA-256 prefixes `fc3f4f35`, `c8df6832`, and `5ab80c7d` respectively). The build's missing `ActorFailureRecipient::take_accepted_step` is needed by `ActorFailureFetch::take_capsule_step`.

The post-turn relay calls that transfer only once its fetch is complete and its guest acknowledgment remains retained; the accepted proof binds the producer, recipient, reference, original Source and exact settled recipient-home address. A stock-limited retry must leave the capsule in that exact home, while a successful funded turn moves it once to `GuestRelayFault::ActorFailure`. The downstream fault exposes bytes and requires a later funded return. The separate Poll flow transfers the acknowledgment, authorizes failed input cleanup when needed, closes the recipient and fetch, then retires the exact native home. These flows are distinct and their existing retirement order must remain intact.

A bounded method-name comparison found all other `failure_fetch` methods used by these two consumers in the frozen implementation. This is not a Rust type-check or a full runtime custody test. The recipient implementation is owned by the parallel worker; this audit made no source edits and launched no build.
