# Funded Compiler Receipt Retirement

The same-attempt persistent creator can now capture `substrate-birth.json` after the compiler staging callback supplies the digest from the detached receipt observer. The funded runner binds that digest to the actual compiler-state allocation owner and byte charge and passes it only after checking the original parent and the authenticated sibling writer. The creator reads the bounded single-link receipt, checks its closed staged envelope against the exact child, parent identity, policy, charge, geometry and detached backing, then pins the file identity and SHA-256 digest. Unknown files still fail the existing bounded inventory check.

The persistent rollback owner rechecks parent custody, its accepted sibling writer and the exact captured sidecar before any deletion. A missing, changed, foreign or unpublished receipt keeps the charge held. The parent journal can retire the allocation only through the existing proof of inactive physical removal, claim retirement and metadata synchronization.

This covers a failure in the original prepared attempt after the detached receipt is authenticated. The later recovered retirement path still refuses the extra sidecar because its accepted durable records carry no digest from the original authenticated stage. Compiler-specific staging wiring can supply `observation` from the existing detached compiler verifier as the callback result.

Five focused tests passed with 103 assertions in `20261217T092848506Z-27616-nfquzm`. The neutral ownership cases cover binding mismatches, wrong phase and owner, a foreign envelope, watermark and unexpected members. Ajv checks the receipt shape and SQLite independently compares the funding and backing fields. The order fixture checks receipt revalidation before removal. The persistent command module loaded in `20261217T092848507Z-27617-6lyjvz`. These checks performed no native filesystem lifecycle operation.

```sh
repo tools exec --light bun -- test './🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/🧹️retirement/🧪️tests/🟦️.ts' --test-name-pattern 'verifies funded staged receipt ownership|stages the original funded sibling|orders the actual funded transaction|traces original request|requires actual entered physical completion'
```
