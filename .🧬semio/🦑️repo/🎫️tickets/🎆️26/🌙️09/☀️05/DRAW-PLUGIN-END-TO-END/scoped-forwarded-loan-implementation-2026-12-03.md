# Scoped Forwarded Loan Implementation

`EntityIdentityAuthority::with_forwarded_work_lender` creates a short-lived authority borrowing the original forwarded continuation and observer, with an explicit caller-supplied lender. It rejects nested lending and other receipt kinds. The borrowed-hop adapter retains the forwarded continuation's existing stage and refusal ordering, while the parent remains borrowed and inaccessible until the scope ends.

The companion VCS test covers success, a refused operation after admitted Work and allocation, observer cancellation, nested rejection, pending-future drop, original authority reuse, and native-receipt rejection. The neutral fixture specifies the expected charges and Work. The existing explicit-lender law is unchanged.

The code-shaped standalone Rust experiment compiled and passed on installed nightly in Rust editions 2021 and 2024. The actual VCS suite has not run: its managed job is waiting for host memory. No claim is made about in-flight effect unwind settlement or the browser's first fault.

The production call-shaped model revealed that a generic observer lifetime cannot be passed to the erased-observer revalidation method. The scope is now specialized for the erased observer and creates a short forwarding observer; the edition-2021 call-shaped model compiles and its assertions pass. The private forwarded-hop object is Send on native and omits that bound on wasm, matching the underlying allocation loan. A reduced model with an optional Send requirement on the returned async future fails; the actual extension contract does not impose that requirement. Actual crate and wasm compilation remain pending.
