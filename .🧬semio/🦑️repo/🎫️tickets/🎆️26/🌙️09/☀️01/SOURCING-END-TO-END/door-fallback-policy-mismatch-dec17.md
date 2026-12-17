# Door Fallback Policy Mismatch

Run `20261216T232142802Z-78227-0ilt45` fails inside the first fallback notice at `🛟️fallback/🟨️.mjs:32`: key `linkFailed`, with `reason` and a twelve-character generation digest. Reaching that line establishes at least one generation passed the intact selection, but the error occurs before spawning it. The entry script catches a live sealed-module import error and passes it into the fallback; the subsequent TypeError masks that original reason, which is not present in the receipt.

The fallback imports `🔣️.json` as if it were a runtime object with `texts[key][language]` and `startReportMilliseconds`. The file is instead a JSON Schema whose localized text constants are at `properties.texts.const[language]`, with `using`, `none`, `current` and `previous` keys; it contains neither `linkFailed` nor `generationFailed`, nor the runtime timeout. A separate `🧬️schema/🔣️.json` describes the older key-first runtime shape. Both held ddb and c121 have the same schema-style `🔣️.json`, so simply restoring that file does not reconcile the mismatch. A coherent correction must align runtime lookup, all notices and the timeout with an authored schema; adjusting only the root lookup is insufficient.

Inspection used direct Node filesystem reads authorized during the door outage; no runtime bypass, process action or product edit was performed.
