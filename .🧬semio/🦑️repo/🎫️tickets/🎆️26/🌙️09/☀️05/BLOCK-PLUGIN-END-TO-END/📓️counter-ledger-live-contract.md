# Counter-ledger live contract recovery

The compiler quote previously failed to import `foldEventCountsV1` from the repository counter ledger. During investigation the live ledger implementation, its policy schema and folding tests appeared concurrently; no edit to those owners was made here.

The current actual-source counter-ledger and fleet client-counter suites passed 17/17 in `20261230T020122468Z-32408-v2e9p1`. Coverage included the schema and independent Python oracle, concurrent event append/fold, and the fleet’s fold interval and preservation of counts. This confirms those imports load and their focused contracts pass; it does not itself establish that the generated compiler storage quote or release supervisor completed. The release owner is rerunning that quote.
