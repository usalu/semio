# 🅿️ A new file kept beside the fleet's (g1-m07, `📬️archive-event.schema.json`, 29 December)

Reading only. No mesh call, no replica command, nothing edited. Paths below are in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`: **follow** = `🔁️replica/🛬️engine-follow/🦀️.rs`, **publish** = `🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs`, **sets** = `🔁️replica/🛬️engine-follow/🧳️sets/🦀️.rs`, **tiers** = `🎣️tiers/🦀️.rs`. Line numbers are live's text.

## Which program m07 runs
**Read:** `bootstrap/code/e13d499a…/sealed.json` was created 21 December 06:32. Its darwin binary holds `was saved before the head` and `take-theirs`, but neither `a put without a base over` nor `unpublished-kept`. **Inferred:** these two rules are newer than m07's program (a string search of a binary, not its source).

## Seen
| Fact | Source |
|---|---|
| m21 put `4c15a110bc21`, base null, 13:14:22, set `1798546453797-000000-g1-m21` of 2 (other member `📬️archive-coverage.json`) | m21's journal, read |
| m07 has read past it: its cursor for m21 is byte 165523 of segment 3, the put starts at 75809 | m07's `attest.json`, read |
| m07 published other files 13:12:09 to 13:12:34, 13:13:49, 13:14:51, 13:16:01; 8 events from 13:11:40 to 13:18:20 | m07's journal, read |
| m07's publish latency p50 24 s, p95 49 s; apply p50 302 s, p95 515 s | `attest.json` `latency`, read |
| At my read (about 14:30) m07's queue was not empty: 72 blobs, checkout 72, incoming 72; the path's blob is not among them | read; differs from the case as given |
| g1-server published m07's bytes `24243b08086b` at 14:30 as `…/RAISE-DEMAND…/m07-archive-event.schema.json` | server's journal, read |
| Both texts parse as JSON | read |

## 1. Which rule decides
**Read (live):**
- A set member whose local file is unpublished with no applied version is `Conflict` (sets 18 to 40). It gets a `conflict-detected` event of reason `set`, leaves the set and "is applied like any other path" (sets 104 to 111). A set older than the horizon (900 s) is released unlooked-at (sets 95).
- In `put` (follow 435): no register row, file differs, no base → `replaces_local` (341) is false because the bytes are unpublished → `merge-or-hold` (475). No merge without a base → fault `unpublished-kept` (484) → `hold_back` (491): the **incoming** bytes are copied to `.cache/f/lost/<ms>-<digest>/` → `keep_local` (184): the local file stays; the register takes the head's entry as `unverified`; the path leaves the queue.
- Publish side, later: `before-head` hold (publish 731) needs the file to be more than 120 s older than the head (`StaleBasePolicy.slackSeconds`). Here 104 s, so it does not apply. Then a base-less put over another origin's head is refused: `put_base_verdict` = `hold` (publish 872, tiers 351), bytes to `lost/`, **the head replaces the file**, conflict recorded (publish 881).

**Noted where:** `.cache/f/conflicts/events.jsonl` (the set event), `.cache/f/health.json` findings (live only), the copy under `lost/`. Not in the attestation.

**Where e13d499a matters:** it lacks the refusal at publish 881 and the fault. **Inferred:** on it nothing ends the state by replacing the file.

## 2. Why m07 did not publish its own text
**Read:** after m21's event is folded and until it is applied, the manifest head is ahead of the register, so the publish pass only retries: `manifest_queued` (publish 359). After `keep_local` this ends. There is no quiet window before a publish (`debounceMilliseconds` 150); `publishQuietMilliseconds` only raises a `publish-blocked` finding. Other holds that would retry silently: churn, module hold, open own set, `publish_blocked`.
**Inferred, not proven:** for the 104 s before 13:14:22 the text does not say which of these, or plain detection time, held it; m07 was publishing other files slowly. **Unexplained:** by live's text the next publish pass after `keep_local` should have refused it and taken the head, and the walk hands every register path to the pass (`⚙️engine/🔏️rules` `walk_step`). That it did not fits e13d499a lacking the rule, but then that program should, by the slack rule, have published m07's text on top, and it did not. I cannot settle this by reading.

## 3. Why converged and queue 0
**Read:** `keep_local` writes the **head's** entry into the register, so the manifest digests the attestation carries are the fleet's, and `Step::Kept` leaves the queue. The drift audit counts a path in `kept_edits` as `pending` and never releases or reports it (`🔄️engine-refresh/🔭️drift` 58). The unpublished-edit log asks for a file written **after** the winner (tiers 478); m07's is older, so it says `none`. `converge.json` `converged` means its own repair plan has no rows. **So no attestation or status field shows such a file.**

## 4. A regular way to take the fleet's version
| Way | Where | Verdict |
|---|---|---|
| Time: publish refusal replaces it | publish 872 to 900 | the only automatic way; live's text, not in e13d499a |
| `repo replica conflicts --resolve <path> --take-theirs` | `⌨️command` 553, `tend_resolutions` follow 240 | **does not change the file** for this conflict: an unheld conflict is only marked resolved (follow 254). Inferred |
| Another new version of the path | follow 341 | inferred: does not take it either; with an applied row it is again `merge-or-hold` |
| Rebaseline of m07 (`meshRebaselineV1`, `🧷️sidecars/🕸️mesh/🟨️.mjs` 914) | publish pass, `restoring` | replaces every differing unpublished file, each kept under `lost/`; far wider than one file |
| By hand on m07: put the fleet's bytes (the copy under `lost/`, or the store blob) over the file | follow 280 | the pass then finds content equal to the head and adopts it. Inferred |

Saving the file again on m07 is the opposite: a newer file may be published over the fleet's (old program: likely; live: refused).

Nothing was carried out.
