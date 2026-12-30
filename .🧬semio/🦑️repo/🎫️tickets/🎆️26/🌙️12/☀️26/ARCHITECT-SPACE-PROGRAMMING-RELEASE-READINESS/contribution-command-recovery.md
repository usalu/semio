# Contribution command owner recovery

The live contribution refresh imports `appContributionCommandV1`, `contributionCommandArgumentsV1` and `hostedContributionReceiversV1` from `🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts`. At inspection, g1-m21 lacked that owner; its contribution-refresh source was an older two-export consumer. Read-authorized g1-m20 returned the three-export owner (receipt `20261227T074046725Z-80426-zdng5c`, SHA-256 `679bacae3513daa0cfcd3c61ae8097adb30db00d4b59916bce32283e1195a552`, 2,535 bytes). Its two relative type dependencies are present locally. g1-m08 and g1-m16 had an older matching two-export variant; g1-m07 and g1-m11 lacked it.

The live owner subsequently gained the hosted receiver and its type imports while retaining its current local command contract. The separate `appCommandInvocation` encoder is not exported by this helper. No source was written and no build or runtime test was run by this audit.
