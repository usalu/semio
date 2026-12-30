# Hydration suffix phase linkage

Frozen 6756 failed an exhaustive member-open stage match because `Phase::VerifyHeadSuffix` had no arm. The current live Store composition operation already includes the explicit `Hydration::VerifyHeadSuffix` stage arm; it appeared concurrently and was retained without overwriting the owning worker. A source comparison checked all 36 current `Phase` variants against the stage match and found no missing or extra arms.

After selecting the stage, the existing owner passes the same step context and retained grant to `hydration.step_store`. Its retained dispatcher explicitly routes this phase to `step_verify_head_suffix`; the phase charges bounded work and preserves its progress cursor. Source inspection is not compilation proof; the next official build supplies that evidence.
