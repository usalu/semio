# Terminal Poll Fence

An accounted semantic Poll failure is marked terminal by the component bridge and attached to the worker result for both turn and frame. The request transport correlates that marker with the exact activation, while the renderer currently consumes it only during typed-operation draining. Subsequent Polls could therefore re-enter the guest and encounter the retained authority fault.

The worker now records the terminal condition on its actor entry while holding the actor turn lock. Later turn and frame Polls fail at that boundary before guest entry. Register and unregister frames and actor disposal retain their existing handling; the original guest fault and source remain in custody until paid retirement. The succession regression exercises a semantic failure followed by turn and frame attempts, then retirement; work-limit remains nonterminal.

The repo test-file request remained pending for approximately three minutes and was cancelled. The regression has not been verified.
