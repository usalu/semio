# Forms site recovery

The active Forms contribution explicitly references the missing site descriptor. The React entry requires variant `forms`; the generated playground catalog identifies `s.forms.forms@1/*#editor`, with no optional engines.

Read-only peer copies diverged: g1-m11 descriptor SHA-256 `1bf807e0e82a360b90d51fcce8a74c15a4cd16542cafc8e65f6483302692dd68`, g1-m20 `3a45c619a58b8e3aff2add10ab5c1c480c7b71ff055cae1adf0c559bf9ebadaf`, and g1-m22 `a52364e854031875610938a2edf87efe81d0291ae1a9689cf900fbfed23fc7f5`. The complete descriptor and artwork pair from g1-m15 and g1-m18 agreed byte-for-byte, matched the Forms identity, and were restored with exclusive creation.

| File | SHA-256 |
| --- | --- |
| `🔣️.json` | `55354ca885e5567819ae74bd410a532ac8fea6a17bd97938ed66203a7b59475d` |
| `forms.svg` | `896fea1773127eb5fcb991d01dbb49303f7af656a0e37a35d378219d05e12082` |

The ticket probe `🧪️forms-site-recovery.ts` passed using `repo tools exec --light bun` (run 20261228T035231808Z-22358-7e61gn). It checks the existing contribution parser, repository schema validator, independent Ajv validation against the closed public-site schema, the Forms variant and empty optional-engine set, and referenced SVG presence. Fleet blocker g1-m07-954 was resolved.
