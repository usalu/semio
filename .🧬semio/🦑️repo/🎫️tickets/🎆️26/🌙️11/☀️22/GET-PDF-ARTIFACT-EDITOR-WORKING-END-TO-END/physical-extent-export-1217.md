# Physical source extent export

Live frozen and Go-grant consumers imported a missing `comparePhysicalSourceExtentV1`. None of retained e67f, 0291 or 9a5c contained its implementation. The checkout snapshot owner now verifies selected coordinates, physical paths, full directory membership and each file's hash and executable bit using the existing stable physical file observer, while rechecking held authority and cancellation. Unexpected entries and symlinks are refused.

Managed lightweight test `20261216T231438118Z-32964-khecku` failed at missing export; `20261216T231515486Z-40777-h6qr9p` passed five checks from the neutral fixture, including independent Node crypto SHA-256, changed bytes, extra file, symlink and absent selection. This is a focused check, not a full promotion or integration verdict. Both invocations used the stored repo generation because the live host capacity policy was separately refused for missing `attaches`.
