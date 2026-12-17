# Held Boot Recovery Adapter Mismatch

The fourth retained Hub log reports `boot-recovery:failed:The "path" property must be of type string, got undefined` without a stack. The catch in `healNativeProcessBootV1` spans boot clock, lease-catalog recovery and image roster, so the message alone does not identify a step.

A concrete mixed-generation mismatch can produce that exact failure: held ddb `healNativeLeakedImagesV1` constructs an `{kind: "images", scope, workspace, roots, ...}` target and passes it to `createNativeBootFsPortV1`. The held adapter recognizes `workspace`. At the earlier inspection the live adapter had removed that branch and fell through to `dirname(target.final)`; an images target has no `final`. Live observation also lacked the images target branch and the adapter lacked its `detachImage` effect. Restoring only the `workspace` branch would not restore the full recovery contract.

Correction: the earlier statement that live heal implemented a separate direct image sweep was an inference from filtered output and was wrong. A full live body read at 23:59 UTC (SHA-256 `0b15b702e49e13457e299108a3ddb0be6db9c928a774b0667e40ff9056ff9b6a`) still constructs the `images` target and invokes the port and recovery engine. The source changed concurrently, so reread all participating files before repair.

The initial lease-catalog target itself uses `directory`, which both held and live adapter constructors recognize. The mixed target diagnosis depends on the actual held/live module resolution of the failing process and should be confirmed by an exact stack or focused non-mutating fixture before treating it as witnessed. No process, recovery action or product source was changed in this audit.

## Portable Contract Recheck

At 00:49 UTC, c121 and ddb recovery observation, action, plan, heal and schema files matched each other. Live observation, action and plan had removed the images target, leaked-image family, `detach-image` step and workspace-root adapter branch, while live heal still constructed the target and the unchanged schema still admitted that family and action. This is an incomplete cross-file contract at inspection; intent and concurrent ownership are unknown.

Live heal also contained newer safety changes absent from the held heal: a producer lease alongside the image lease for a designated partition, reverse release of acquired leases, refusal to detach a matching partition when its lease namespace is unavailable, and rechecks around detachment. A wholesale held-file restore would discard these protections. Moreover, that live code referenced `leaks.producerPartition` and `leaks.producerResourcePrefix`, but neither was defined in the unchanged recovery schema. A matching image makes the former an undefined argument to `join`, another concrete candidate for the observed path error. The exact failing call remains unobserved.

A bounded repair should reconcile the whole target/plan/effect contract while preserving the newer lease safeguards, and establish the missing producer constants against their real owner before enabling that path. No detach, recovery or product edit was performed by this audit.
