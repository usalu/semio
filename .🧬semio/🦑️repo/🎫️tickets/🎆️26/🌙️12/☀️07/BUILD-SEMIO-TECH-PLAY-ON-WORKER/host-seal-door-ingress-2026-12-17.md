# Host Seal Door Ingress

The door resolves a detached host's seal to a newly issued retained-group pin before entering the existing trampoline. It removes the locator from the child environment, passes the group and door digests with the new pin, and releases its pin on all exits. Invalid or unavailable seals refuse; a sealed-module import failure cannot fall back to a different generation for a host seal. The trampoline retains responsibility for validating and adopting the pin.

The focused ingress test passed two tests and 11 assertions in run `20261217T003745760Z-67467-z3xpu6`, covering invalid and absent groups and release after a failed start. The retained-group integration fixture was updated to use the same ingress. Its run `20261217T003727897Z-67130-s2rpj1` was blocked before ingress by the unrelated live host capacity policy/schema mismatch `/attaches is not allowed`; it needs rerunning after that mismatch is repaired.
