# 🧪️ resident-fixtures — two stale resident tests

`bash apply.sh --apply` (without `--apply`: check only). Both are test faults; no product change.

- `🔏️identity/isolation.test.ts`: expected an incomplete signing policy. The committed schema has carried the fixed identifiers since 12-17, so `requirementV1` answers the requirement. Green.
- `🪤️grant-livelock`: the fake workers had pid 1 and 4242. They now have a pid no process can own and `suspend`/`resume` ports, so no signal is sent. The refusals are gone; the suite stays 3/3: "looping" and the 120 s timeout remain. In the "never grantable" case the pool, after six refused asks, lets the minimal load run alone and grow (its own message says so) and the fake worker never finishes; whether the test or the product is right is open.

## Found: other fakes can stop a real process

Many slice pool tests give their fake worker pid 4242 without a `suspend` port. A pause then goes to the real tree of pid 4242 if a process of that pid exists and belongs to the user (`createOwnedPauseV1` takes the live process as root).
