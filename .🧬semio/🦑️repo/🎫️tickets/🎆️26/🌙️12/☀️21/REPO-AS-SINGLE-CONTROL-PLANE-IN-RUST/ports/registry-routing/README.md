# registry-routing (step B)

Independent of the other patches. **Changes which backend's operations retire a funded child (deletion routing): second reader.**

`sh apply.sh` checks, `sh apply.sh --apply` applies.

- facade names no backend id, no platform, no cleanup module: ids come from the registry, the directory or the record;
- funded retirement: the journal is the registered backend that holds a pending record of the directory, else the
  backend of the opened child; a completion is verified by that backend (`settleVerifiedNativeStorageChildV1(…, id)`);
- host-funded Darwin open refuses a backend without mounted volumes;
- product fix: `💾️state` (observe and handoff) hardcoded `fixed.dir`; macOS children are `fixed.dmg`.

Checks (tree copy): dispatch 4/4 (the facade law was red); platform 2/2; funded-retirement 11/11; retirement-backend
16/16; lifecycle 6/6; remount 1/1; mounted-read 2/2 (was 1/2); names 8/8; cache retirement 57/3 as before.
Still red as before, step F: retirement-route 0/4.

## After the reading

- the three lookups of an existing backend (funded mounted child, recovered mounted child, `💾️state` observe and
  handoff) keep its owner under another selection (`reuse`);
- two backends with a pending record refuse; a backend must be able to resume, verify and finish before it resumes
  or retires a funded journal; three new rows in `funded-retirement-backend.json`.

Checks: retirement-backend 19/19; funded-retirement 11/11; dispatch 4/4; lifecycle 6/6; platform 2/2;
mounted-read 2/2; names clean.
