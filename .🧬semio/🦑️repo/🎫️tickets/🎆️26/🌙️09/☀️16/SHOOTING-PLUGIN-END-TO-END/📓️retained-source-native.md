# Retained Source Native Compile Recovery

Installer 3267 exposed an absent retained test supports predicate and retained source owner methods. Restored the g1-m03 exact byte comparison between the retained-test policy in the requested root and the policy embedded in the native binary. It fails closed for missing or changed policy.

A concurrent writer restored the g1-m03 retained owner during inspection. Its acquisition retains the checkout ledger and validates the exact physical root, manifest, workspace and required input digests; recheck verifies those held files. The expected HeldCheckoutInputs lower APIs exist. The peer implementation was inspected but the restored native APIs and existing neutral tests have not been compiled or run in this pass. No Cargo or installer was launched.
