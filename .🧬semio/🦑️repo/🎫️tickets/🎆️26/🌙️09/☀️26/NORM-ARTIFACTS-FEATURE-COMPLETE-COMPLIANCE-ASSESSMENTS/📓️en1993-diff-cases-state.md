# EN 1993 Diff Case State

The Structural compiler reported missing state ownership on `En1993Diff::cases`. The field is a `CaseRowDelta` absorbed and applied to the persisted snapshot's `cases`, whose declaration is `#[state(artifact)]`. The EN 1992 and EN 1994 corresponding diff fields use the same annotation; an independent coordinator scan found the same contract across the remaining relevant families. Added exactly `#[state(artifact)]` before the EN 1993 diff field, preserving all other live bytes. Result SHA-256: `a2fa42c8549e1d571aa170756f77ad8354681b45f622a4ac754945437665f48f`.

`repo limits --language=en --strict` on the changed file passed: one file, one compile unit, no near or over limits. No compiler was started; component rebuild is pending.
