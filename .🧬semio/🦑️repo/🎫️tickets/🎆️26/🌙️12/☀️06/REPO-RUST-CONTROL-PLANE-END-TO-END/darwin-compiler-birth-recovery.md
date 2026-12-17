# Darwin detached compiler backing recovery

Two original-source cases reproduced in `20261217T074436213Z-19318-o7t5hl`. An image and matching staged record could both describe only the seed size and still be reused. Replacing the empty `m` directory under the same partition parent also left a previously staged intent valid.

The staging owner now compares a recovered image to the full reserved filesystem size before reusing its staged record. The original intent and each custody check include the identity of the optional empty mount directory. A missing or replaced directory changes that observation. Current funding, platform size cap and original lease checks continue to apply.

All six staged-birth, receipt and substrate tests passed with 344 assertions in `20261217T074455091Z-19665-hzd53j` at 256 MB. The neutral retry cases also matched SQLite. Six compiler-open and release-preparation tests passed in `20261217T074524312Z-20130-ivaznh`, including refusal before capture and closure of the compiler reader.

The staging tests use injected Darwin storage observations. There was no live backing creation, mount, production compile or installed release. The activation and publication work and the 96 GiB versus 32 GiB policy mismatch remain open. [Backing ownership audit](darwin-release-backing-owner-audit.md)
