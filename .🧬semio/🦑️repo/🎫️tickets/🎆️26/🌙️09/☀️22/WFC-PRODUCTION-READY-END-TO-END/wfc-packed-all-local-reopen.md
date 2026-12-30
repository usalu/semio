# Packed WFC browser-local reopen

`wfc-packed-all-local-reopen.ts` validates an exact candidate receipt and its files, then runs the five WFC editor routes in fresh same-profile browser contexts. It reuses each route's author window and seed form from `wfc-browser-cases.json`, selects the alternate seed if the preferred value is already present, and observes the public JSON export before and after the edit. After the saved indicator and a reload of the unmodified route, the complete exported JSON must equal the edited snapshot, with the expected schema and changed seed. Browser page and resource failures fail each route. Evidence for successful routes is written under `🗑️generated/all-local-reopen`. An interrupted run fails.

`wfc-packed-persistence-cases.json` covers all five schemas and negative cases for unchanged seed, lost fields, wrong schema, and wrong seed. The proof and an independent Ajv schema oracle agreed on all cases, while the route test checked the seed form against each existing journey (repo run `20261228T022549592Z-32131-mft5dh`: two tests, 30 assertions). The runner resolved its imports and refused an incorrect digest before starting a browser (`20261228T022740756Z-35491-kxjkck`).

After a fresh canonical WFC site candidate and receipt exist, run from the repository root:

```text
repo tools exec --light bun -- <ticket>/wfc-packed-all-local-reopen.ts <candidate> <receipt-sha256> chromium en
repo tools exec --light bun -- <ticket>/wfc-packed-all-local-reopen.ts <candidate> <receipt-sha256> webkit de
```

No browser was started for this addition. No candidate has passed this new all-route acceptance yet. The separate Grid2D import/reload and two-tab takeover probes remain required; this runner checks only browser-local edit and same-route reload, not file import, exclusive-writer handover, cross-device sync or offline navigation.
