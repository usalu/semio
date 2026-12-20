# Mounted Backing Duplicate

The native compiler reported duplicate `first_occupied_mounted_backing` definitions in the empty-backings owner. The first implementation covers backing release, factories, roster scopes, and aliases. The second checked only mounted backing release failures and did not cover the full terminal-release conditions.

The live file changed concurrently before the attempted edit: the incomplete second definition was already removed. The remaining file SHA-256 is `7efa774b225ff1f72f21a71568464c8a89714723a3db3d04859f6247f281a039`, matching the authenticated g1-m02, g1-m04, g1-m12, and g1-server copies. A focused static check confirmed exactly one definition and the comprehensive checks. No build was launched. Advisory claims remain held until the coordinated capture.
