# bounded-listing (step E)

**Apply after `removal-followups`** (same file). It touches a sweep that deletes: second reading by sync-ready.

`sh apply.sh` checks, `sh apply.sh --apply` applies.

- attach recovery reads one entry of the root (`firstEntry`) instead of the whole listing;
- `sweepOrphanSiblingDirectoriesV1` reads the fence one entry at a time; what it judges and deletes is unchanged,
  the returned list is still sorted. Each folder is reported as soon as it is removed, so a listing that fails midway
  hides none. Removing while reading may skip a folder; the next process takes it (the sweep runs once per process).

Checks (tree copy): command suite 13/13; contract persistent law 1/1 (0/1 before: it forbids `readdirSync(`); names 1/1.
