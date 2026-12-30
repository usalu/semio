# CompletedInput settlement static review

The inspected through helper captures the callback result and actual work before outer settlement, debits the work and posts captured progress before propagating an outer failure. Both call sites preserve an owned nested PackRefusal in the existing issue or late-issue owner; late issue retirement precedes the next intrinsic close. Successful advance output stays in the intrinsic owner until explicit take or close.

No definite lost receipt or refusal was found in the inspected paths. The injected outer and combined receipt refusal tests are authored but uncompiled. This is not a full lifecycle or concurrency proof.

Follow-up: the pack close path calls a permit check using ordinary should_yield before its retirement-aware effect. An active original-retirement loan can bypass an expired deadline only through retirement_should_yield, so this check may keep close blocked under an expired deadline. The owner was notified to verify the call context and repair/test if applicable.

The owner changed the permit selector to use retirement_should_yield for close; its normal and close callers pass false and true respectively. Static review found the expired-deadline fixture directly exercises that admission choice. It does not execute a full intrinsic close and has not run natively.
