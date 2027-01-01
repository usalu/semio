# BIM release r08 interaction corrections

## Outline command outcomes

The selection outline treated a fulfilled dispatch Promise as an applied page change. The Shell input ledger also fulfills with refused and superseded outcomes. The r07 fixture reproduced a stale requested focus target jumping to the wrong row when the requested page later appeared through an independent update. The r08 outline retains the requested target for an applied response and clears it for refused or superseded responses. The published anchor and offset continue to gate whether the requested target is used.

Red run `20261231T195000231Z-40072-d2lmg5` reproduced the focus error against exact r07 source. Green run `20261231T195015892Z-43512-nvpmfo` passed 14 assertions in the source-bound React fixture, with English and German inputs and a SQLite oracle. The review SHA-256 is `6eb7eea8075c282af7719f3628a5e7df2170a6d24f0c4582f6948b5e189f2713`.

The outstanding paging race between different anchors is separate. The Section queued index checks its request generation and document revision, but publication ownership for a displayed Plan or Section anchor was not established. See [the cursor ownership study](bim-outline-cursor-ownership-plan-1231.md). This review makes no change to backend cursor ordering.

## MEP Backspace preview

Deleting the last vertex previously left the preview snapped to the removed vertex until the pointer moved again. r08 recalculates the preview using the saved raw pointer and current snap context. This includes the transition to zero anchors. The review preserves cancellation behavior and stages a Rust regression covering ghost and click identity. Run `20261231T195019065Z-44295-2kid0l` passed 2 tests with 13 assertions against a language-neutral geometry vector and SQLite. The Rust regression has yet to compile or run. See [the MEP preview review](mep-route-backspace-preview-1950.md).

## Release handoff

The r08 review SHA-256 is `009ff3e0394e4c046f009e886ec0ce7c092955997a406296c6fdf086209d227d`. Ancestry run `20261231T195102598Z-53739-0t8jy6` verified all 99 preimages, including 49 from prior layers, 14 from frozen inputs and 36 additions. The r08 selection SHA-256 is `eb69fbff7d0cd1c3a12c9cd0cba30cd1f6a9abbea756e6f9f0659653510c9deb`. Release continuation `20261231T195129461Z-59362-2gr03j` is armed against the existing native resolver and verifier. The 89-file browser acceptance suite remains at `5ca05d7d584af655434c2d31d73fd0ade43af43283086f4483fe88f3126a84f5`.

The native resolver is still waiting for pixels-pattern at 250 of 254 workspaces. This is the existing capacity request. The native stage and canonical source artifacts have yet to be issued. Mounted browser acceptance, performance, upgrade continuity and verified placement are pending. No new build was written to the Pages checkout.
