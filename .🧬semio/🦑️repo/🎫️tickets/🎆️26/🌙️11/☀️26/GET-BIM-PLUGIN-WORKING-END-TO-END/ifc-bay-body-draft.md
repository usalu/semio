# Basement Bay Body Draft

Private additive stage: `🗑️generated/ifc-curved-wall-body-draft`; updates SHA-256 `67078203a87fd7385ef88b2bb1a11d10240d49cbad01c4aedb4120d205346737`. Base: `zzx-house-bcf-basement-bay-closed-profile`; additionally requires `zzy-bay-profile-receipt`.

The draft prepares a source-bound basement wall local placement and extrusion after the typed composite profile. It reuses the swept owner’s paid upward direction donor, source storey inventory, actual writer origin axis and once-only up direction, and creates the canonical depth internally. The caller must revalidate the original curved-wall source datums and supply them each turn. The same-writer replay checks the typed profile, placement, direction and canonical extrusion depth.

Replay charges at most 1,000 work units, plus one for the tail test; the receipt quote itself costs one work unit. The maximum mounted turn fuel remains unverified. Calls that repeatedly charge the profile, source storey keys and 512 units could fail to progress if that maximum is too low. This draft must remain fenced until fuel admission, source replay, cancellation/retirement, syntax and compilation are independently validated. No build, test or source publication was performed.

## Audited successor

`🗑️generated/ifc-curved-wall-body-final/updates.json` SHA-256 `faa250aba6dfcd01dc33f0bf8ac0e88deef1ac20cfa76414adf44578c701dc52`; body SHA-256 `07f27432fd843a5b4256078f7c11f02ed73bda562b158f4a701121dbc045691f`. Its preimages match `zzy-house-bcf-bay-profile-loans` and the APIs remain unchanged. The previous nested up-direction receiver required at least 1,024 work units in addition to the surrounding checks; the successor instead validates and retains the existing same-writer issued direction. The fixture confirms placement [602,486,2], profile 601 and extrusion refs [2,522]. Replay remains bounded by 1,000 work units, plus one to check the frontier; mounted fuel remains unverified.

Nightly rustfmt parsed a scratch copy successfully. The registered repo tool wrapper failed before starting it because its host sampling module lacks `hostAvailableOrFreeBytesV1`, so the authorized local fallback was used. No compiler or runtime test was run.
