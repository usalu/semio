# 🚏️ `serve` and `rebuild` answer where the grant stands

a) Missing: a boolean could not both stop a plan without booked memory and let a refusal end.

b) Cut (`1-named-grant-outcomes.patch`, TypeScript and schema; no Rust):
- Gate: both answer `booked | serving | lent | released` (`hostGrantStandingV1`, `GrantStanding` in the ladder schema). `rebuild` also takes back a lent service. The `<id>.rebuild` marker still acts only on a serving grant.
- Coordinator: `booked` plans; `lent` waits and is asked again; `released` books anew through `book`; any other answer refuses this plan (`host-graph-capacity-refused`, retry later, never counted as a repeated internal failure). The next plan asks afresh.
- `withRootCommandCapacityV1` offers `book`; the command host passes it on.
- A wait over 1 s is reported as progress (`host-capacity-wait`, en and de) and ends with the plan's cancellation.
- Laws: one table (12 rows), `overlap.test.ts` changed only in the shape of the answers, a real-broker law (booked by a child, lent, released), grant standing with a Python oracle.

c) After, in an overlay sandbox: service-capacity 22/0, overlap 8/0 (live 6/2), ladder gate 5/0, root-command 20/0, serve-marker 1/0, declare-ladder 1/0, rebuild-wait 1/0, grant-standing 1/0, host 44/0, protocol 23/0, plan-keys 1/0, lease-wait 3/0, failure 21/0, 6/0, 2/0, service 37/0 (one run of three had 36/1 in the native watcher law, under parallel load).
- Unchanged red: `📖️texts` law (`cas.language-en-or-de-required is unused`, same without the patch).
- `⌨️command` 2/1 only in the sandbox copy (temporary root outside the checkout); 3/0 live.

Not run: type check, Rust build. The Rust twins still answer booleans where they have them.

`sh apply.sh` checks, `sh apply.sh --apply` writes. A running service keeps the old code until it reloads.

`reverts-live.py` lists lines of `service-reds` (patch 1) removed here: intended, they are the boolean coordinator and its boolean cases that this patch replaces.

## 2-lent-pause (follow-up; patch 1 is live, so `apply.sh` defaults to this one)

Between two asks after `lent` lies a cancellable pause (`serviceCapacityLentAskMilliseconds` 250; the notice delay is the policy value `serviceCapacityNoticeMilliseconds` too). Law: a grant that stays lent is asked at most once per pause and not after cancellation.

Without it the law fails (38587 asks in 278 ms); with it service-capacity 23/0, overlap 8/0.
