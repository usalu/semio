# Authorizer Memo Bootstrap

The live authorizer caller imported the removed `nxAuthorizerMemoDirectoriesV1`, preventing the live build tool from loading. The memo owner now exposes directory-path derivation and identity verification; the read-session owner retains the original directory identity promises.

Compared the live caller against the current `g1-m03` caller over the authenticated fleet read gate and applied only the differing integration points. The resulting caller matched that peer exactly at verification. Capture now reuses the admitted ancestry identities, read-session reuse requires original directory proofs, and normal and partial memo replay verify the remembered directories before returning. The partial replay also binds changed-file reads to the remembered ancestry. Existing byte, observation, package-resolution, cancellation and refusal checks remain in place.

`repo tools exec bun -- test` ran the actual ancestry, read-session and memo capture-structure files: run `20261220T141632905Z-61847-pfozdp`, 13 passed, 0 failed. An earlier invocation `20261220T141620069Z-61572-3w1x2h` was refused before testing because its Bun operands lacked `./`; the corrected run passed. A further memo suite request `20261220T141650674Z-62459-41p6yo` waited on capacity and was canceled to avoid competing with active CAD jobs; it has no verdict.
