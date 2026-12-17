# Native unstarted recovery repair

The active receiver protocol and original slots call `NativeRetirementDecodeControl::cancel_unstarted_recovery`; the retirement control had lost that method while its native frame retained the actual cancellation primitives. The unsealed Base staging directory .t11124-af0f35f7 contained that inconsistent pair.

The restored control routes Fresh, interrupted Grant, Granted, and provably unstarted allocation through their original resident frame and issuer. Pending callbacks remain resident. Already-started and other phases return None to the existing recovery driver; no semantic producer is invoked by this method. The existing public unstarted-grant and unstarted-allocation wrappers are restored for their issuer tests.

Existing lower tests include `retirement_control_cancels_the_original_granted_action_without_starting_it` and the allocation test in `producer_reply.rs`. No native compile or test was launched; a fresh snapshot and real issuer runs remain necessary.

The reconstructed control was replaced with the exact cancellation section from previously compiled held capture 19590f953368. That established owner rebinds the original Source before cancelling a grant or allocation and before retrying an unallocated action. It lets the existing recovery driver handle a grant recovery already in Settled state. Live source still requires a fresh capture and compilation.
