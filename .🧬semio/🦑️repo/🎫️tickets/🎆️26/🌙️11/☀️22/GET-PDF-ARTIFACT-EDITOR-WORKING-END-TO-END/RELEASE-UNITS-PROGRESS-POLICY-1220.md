# Release Units Progress Policy

Installer run `20261220T131549951Z-88918-8lf2wh` failed reading the implementation closure with `tooling.releaseUnits.resourcePrefix` undefined. The process progress formatter references that field for all applicable activity.

Signed peer g1-m13 supplied progress schema SHA-256 `e5ef99d36a06cb867748f781f12d97e37ef540d503e7ec6ec49e8ac32c47fe1e` containing the missing `tooling.releaseUnits` prefix, canonical count pattern and English/German labels. Live and three other peers lacked it. Comparing schema objects showed only this field and an unrelated `sourceAdmission.minimumPublicationMilliseconds` difference; only the exact peer `releaseUnits` hunk was added. Existing `maximumCompleted`, authority, and unrelated progress fields were preserved.

The neutral formatter regression failed before repair on the reported TypeError (run `20261220T132038572Z-3689-7751je`) and passed after (`20261220T132059526Z-4795-2hmuya`, 9 assertions). It checks valid and invalid counts against an independent SQLite result and verifies ordinary implementation-closure progress. No release or installer was started. Blocker `g1-m12-988` remains pending fresh installer verification.
