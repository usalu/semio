# IFC4 normalized ratio editing candidate

The authentic IFC4 house IfcWindow #996 → relation #5682 → set #5681 → property #5680 starts as IFCNORMALISEDRATIOMEASURE(0.55), Unit $. Its exact source and current revision are bound by the R273 Count source-open owner. The new scalar lane proves the private occurrence/set/property graph and catalog REAL type, independently validates both original and submitted decimal tokens against IFC4's inclusive 0–1 domain before binary64 rounding, and retains exact normalized values in the shared numeric event ledger. A separate parser and wrapper preserve IFC4 ratio semantics; IFC2x3 explicitly rejects both ratio eligibility and edits. The scanner batches Count and ratio slots in one bounded traversal using the shared STEP reader. Existing limits include 64 Mi UTF-16 source code units, 4096 requested ids, 128 numeric characters and exponent magnitude 4096; nonzero binary64 underflow is refused. No unit conversion is performed.

ifc4-ratio-integration-overlay.ts exports ratioIntegrationUpdates() for guarded postimages and ratioRemovals() for the one guarded deletion. It is composed against the exact R273 Count postimages. The new IFC4 numeric-source.ts replaces count-source.ts; the latter must be removed under the listed exact preimage in the same installation transaction. A bounded source-tree scan 20261229T233614659Z-30374-qqges6 found the owner was the sole source importer of the old file. The new module has mixed numeric logic; no forwarding compatibility layer is proposed. All these are ticket-only until separately staged.

- ifc4-ratio-integration-overlay.ts: 0c8e474105a2369daa18f59f0386f6b8e0b97bc06e3eaaa22cd051317c49d816
- ifc4-ratio-owner-overlay.ts: 1a38e01c238b7246d1c0c7461abf77bb6c584edb81cbf1e48c020f9227edfa38
- ifc4-ratio-graph-overlay.ts: 3c23d07dc45a2f6da40cd8027da1583b5095a5e18f9964dd62c71cb93ef29785
- ifc4-normalised-ratio-domain.ts: 6eec7576299cf58cbc961c75a8f35419c5fd6290494f417fa5f03a4860dfa176

| Production path relative to repository | Preimage SHA-256 | Postimage SHA-256 |
| --- | --- | --- |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts | 0cdc706a65b7ba20929f484425364dc2cd02ccc1bddb64bd0abb4751381d5b81 | cfb07969b8c6962b6e0dbba196f9d3a5ca6307d84daaa1c491acd23e81c380aa |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts | 32d823cec98a230e9d7227fcc7be566346ea83dfae94a51b24b9a3235414d98d | e77c60ea86fefc4efa5597cf9e49ca35da9614bcbbf0b21bb17c5b0765bb21ab |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/private_label.ts | 05c5e718cc3ba784ac5c2da164f1caa15a26dbebde2750f7c11635b6003b24ba | 79390f7e8f091d9beddc8944232bcea835e7e429a3239df2159e1937b4d42bbc |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/normalised_ratio.ts | absent | 6eec7576299cf58cbc961c75a8f35419c5fd6290494f417fa5f03a4860dfa176 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source.ts | cd7923832d40bebba78be64624bfa874a8288df4949b7f3839cad55ec68178a7 | d4a10d6dfbb758969674012cb49aa921f5c5a2f0aadc7f70fcb53aea772b29a7 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-scalar-ui.ts | cecf23885754be391637148d133edf916d507774f2b0f2614cd5a1d108de9d0c | c3d4431d1d52c4f65603b78481d86b2839bb950bc435c6ad9ec57eca6081d6ff |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts | 6c1f5cae6cb795a8219de9b86cefd40f297d6ee00757100ae2fb825ec93e50c3 | a082ca38ff93932a277e653e56710f988b462a9e2b13a9b5965cd445934db192 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts | 8e401039da1af08aa2e6911870cc010eec0a7fe4a78b5db1089e56903d89c889 | d3264258d3e2ccc6d6b71d5c7bffbe6e888fd197959c22a3d491568aabed227d |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-replay.ts | 11071e12cc7cde67ed3546c9643dcece594ac66859e22e0c6a2831068b6b9473 | e3b4751091d61199d1afc39eb61294ee357c5b5aa6895357f8e4995c1b56a555 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts | 580d489d781f701a42a17dd060f8571e90b0d64ff9a01eafca22bbf0e411122b | af780be6f210a31b739f5a19ebaa1972c593b96354021b51367838b247292346 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/numeric-source.ts | absent | 9ee2a4a25f762d84c07ba85011b23cadd5bc49459a4f7260eb81af461017d4c4 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/count-source.ts | 644ddb6972398613332813a6ba47d6edc155b72e3100bb9c8d8c645e72504a89 | absent |

App source is not changed by this overlay. Two exact eight-file builds e and f matched official inventory 6a0c6505c86be8cc128f4bfc48b59f9081252c5b026a8003896017af51d425fb (20261229T233916571Z-35122-857r9a). Strict app/worker passed 20261229T233824824Z-33929-agz7lp. Chromium against exact e passed real ratio editing, rounded-outside rejection, exact Undo/Redo and draft restore, shared/unit refusal, German no-op, dirty-draft Keep/Discard, fresh worker replay, and existing Count UI (20261229T233834164Z-34124-vvavov, 10 tests/62 assertions). The final explicit IFC2x3 eligibility/edit rejection passed 20261229T233805105Z-33592-14jbkl. Combined ratio/Count owner history, mixed wrapper scanner, source ownership/cancellation/staleness, same-rounded distinct decimal and branch tests passed 20261229T233651266Z-31411-1q7iu8 (12/78). Independent WebIFC 0.0.81 decoded the worker export 0.55→1 with wrapper retained and all 6051 other records equal; output SHA-256 1d38efc75764162688c1f4764b3402855b9c0f2e0f26e8b18d44657d4242142f (20261229T233923694Z-35247-lx44sk). Neutral cases and independent decimal.js/Ajv boundary check passed 20261229T231839198Z-92956-rgfnvg (1/21).

The full managed release suite and stock Firefox remain unrun. The enclosing application is a shared worktree: recheck its current source and all listed guards when composing, and apply the deletion only in the same guarded batch. No ordinary source was changed.

## Final R276-composed revision

This section supersedes earlier overlay hashes and the prior pre/post table. Natural integer and scientific UI inputs such as 0, 1 and 1e-1 are normalized into REAL tokens; raw IFC source validation remains strict. Incomplete and oversized drafts remain invalid, without modifying their field or source. The direct input suite passed 20261229T234309358Z-40660-4ycz56 (2/13).

- ifc4-ratio-portable.ts: 615078ea73aa2b9d2afbb936e7f05932a6b33593a888fa2375d3e2e4308a290a
- ifc4-ratio-integration-overlay.ts: 993acade24ec9dec1e67b3b953299f78db32354a3faa55b78c6b0a848f69da07
- ifc4-ratio-owner-overlay.ts: 1a38e01c238b7246d1c0c7461abf77bb6c584edb81cbf1e48c020f9227edfa38
- ifc4-ratio-graph-overlay.ts: 3c23d07dc45a2f6da40cd8027da1583b5095a5e18f9964dd62c71cb93ef29785
- ifc4-normalised-ratio-domain.ts: 6eec7576299cf58cbc961c75a8f35419c5fd6290494f417fa5f03a4860dfa176

| Production path relative to repository | Preimage SHA-256 | Postimage SHA-256 |
| --- | --- | --- |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts | 0cdc706a65b7ba20929f484425364dc2cd02ccc1bddb64bd0abb4751381d5b81 | cfb07969b8c6962b6e0dbba196f9d3a5ca6307d84daaa1c491acd23e81c380aa |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts | 32d823cec98a230e9d7227fcc7be566346ea83dfae94a51b24b9a3235414d98d | e77c60ea86fefc4efa5597cf9e49ca35da9614bcbbf0b21bb17c5b0765bb21ab |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/private_label.ts | 05c5e718cc3ba784ac5c2da164f1caa15a26dbebde2750f7c11635b6003b24ba | 79390f7e8f091d9beddc8944232bcea835e7e429a3239df2159e1937b4d42bbc |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/normalised_ratio.ts | absent | 6eec7576299cf58cbc961c75a8f35419c5fd6290494f417fa5f03a4860dfa176 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source.ts | cd7923832d40bebba78be64624bfa874a8288df4949b7f3839cad55ec68178a7 | d4a10d6dfbb758969674012cb49aa921f5c5a2f0aadc7f70fcb53aea772b29a7 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-scalar-ui.ts | cecf23885754be391637148d133edf916d507774f2b0f2614cd5a1d108de9d0c | 2a1ad8d0779b03192fd3b53f5caa9e213b3b024ec76e874c6b06d2fe9b978202 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts | 6c1f5cae6cb795a8219de9b86cefd40f297d6ee00757100ae2fb825ec93e50c3 | a082ca38ff93932a277e653e56710f988b462a9e2b13a9b5965cd445934db192 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts | 8e401039da1af08aa2e6911870cc010eec0a7fe4a78b5db1089e56903d89c889 | d3264258d3e2ccc6d6b71d5c7bffbe6e888fd197959c22a3d491568aabed227d |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-replay.ts | 11071e12cc7cde67ed3546c9643dcece594ac66859e22e0c6a2831068b6b9473 | e3b4751091d61199d1afc39eb61294ee357c5b5aa6895357f8e4995c1b56a555 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts | 580d489d781f701a42a17dd060f8571e90b0d64ff9a01eafca22bbf0e411122b | af780be6f210a31b739f5a19ebaa1972c593b96354021b51367838b247292346 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/numeric-source.ts | absent | 9ee2a4a25f762d84c07ba85011b23cadd5bc49459a4f7260eb81af461017d4c4 |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/count-source.ts | 644ddb6972398613332813a6ba47d6edc155b72e3100bb9c8d8c645e72504a89 | absent |

R276 ordinary app SHA e43924d826d884d3201ebf1d7e2e5d6a13a3c1a5b4fdc3d4d1e4273aa43840c5 was observed before and after independent builds g/h; both matched official eight-file inventory b8b55dc577e11a07b502baa370e62d1d5296c45ae3bc3f41ca6aa4a5f4410618 (20261229T234413588Z-42072-6m4sso). Strict passed 20261229T234345512Z-41530-asi11h. Chromium against exact g passed real ratio editing with partial draft preserved, integer-boundary entry and rounded-outside refusal, export/history/draft, shared/unit refusal, German no-op, dirty-draft guard, fresh worker replay, and existing Count UI (20261229T234354614Z-41706-iu6u4r; 10 tests/64 assertions). The deletion remains a guarded atomic part of the plan. No ordinary files were changed.
