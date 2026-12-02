ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H372/stage (gate check pending (train); no ordering constraint; touches land tools, rebase right before landing)

# H372: a staged land policy is validated against the schema staged with it

Defect: landBuildOverlayV1 read a staged land policy with readLandPolicyV1(parsed), i.e. against the LIVE schema, so a stage changing policy and schema together was refused with land-policy-invalid (H353 inp, H361 stage-A, H356 H349a).

Fix (3 files):
- land/🟦️.ts: readLandPolicyV1(value, document=live schema); a malformed schema throws land-policy-invalid too. New landStagedPolicyV1(changeset, policyFile, schemaFile): each of policy and schema is the staged file when carried, else the live one, and the policy is read under that schema. This also refuses a schema-only stage the live policy no longer satisfies, and a malformed staged schema (compile failure). Live use (default arguments) is unchanged.
- land/🔬️gates/🟦️.ts: landBuildOverlayV1 uses landStagedPolicyV1; staged policy inputs are copied as before.
- land/📥️inputs/🧪️tests/🟦️.ts: new test with 8 fixture stages (nothing, policy only, policy+schema together, key unknown to live schema, invalid under own staged schema, schema-only newly required key, schema-only widened, malformed schema); results compared with an independent Ajv validation. Case 3 fails on live (refused).

Scope: the generalisation is done for the land policy/schema pair, the only site that read a staged document under the live schema. Other staged pairs have no such reader today.

Proof: repo land check on the stage, first run all gates passed on 3 files (typecheck 98 s, suite-law, tests 208 s, local: no idle worker). Gates file then rebased (live changed in baseline split hunks); recheck result in coordination line.
