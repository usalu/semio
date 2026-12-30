# 🧭 Pages replacement route, 29 December 2026

No Pages files were written. The observed checkout HEAD is `d1c7136d41ec3210b28b52beaf481dac68b9be8f`. The audit records five modified tracked files and 1,345 untracked files; this is intentional local work, not a clean historical checkout. The installer currently refuses it before installation. It also deletes every baseline-owned file and therefore cannot be pointed at the audit inventory without separately retaining the prior release trees.

Protected observations (SHA-256):

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| CNAME | 18 | 28dcf6b3cdd411aa2e9e331318fa1d5bfee7fae5a200d82a9655f611926f090f |
| README.md | 21 | 19f6f38be213f0520e5840c0187cd3feb3fef8c5b1062b95fe8475ee81d032a8 |
| .nojekyll | 0 | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
| release.json | 17198 | 4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a |
| storage-worker.js | 81796 | 913e3f3bc31d5adbce88c02b9e2651cd53adb16ff9e59462ef4b47f70314cf54 |

Current `release.json` trees: `/🔌️plugin-modules.e52d3ac4495dcc1b/`, `/renderer-modules.fc581c8cea36c792/`, `/🖼️assets.58728a160cdfa62c/`, `/🧶️bundles.05582dcb105b637f/`. Preserve all files under these exact trees, and refuse collisions with unequal bytes. Preserve CNAME, README, .nojekyll, .git and other explicitly protected metadata. The metadata observations above are not an exhaustive baseline; take a full path/size/SHA-256 inventory of every non-Git regular file (reject links, aliases and special files) and bind the actual HEAD and Git index/status before any plan, then repeat under the publication lock just before mutation. A concurrent non-cooperating writer remains a race unless it observes that lock.

## Candidate-specific route

The managed site publisher produces `.semio-site.json` and `readSitePromotionCandidateV1` validates an externally supplied receipt SHA-256; `pages-install.ts` explicitly rejects a release-mode candidate. The 1228 finisher instead writes `release.json` and hashed trees, without that ownership receipt, and embeds the previous release into its worker. Treating one as the other would not establish acceptance or previous-release continuity. There is no common verified candidate contract in these inputs, so no installer was adapted and no apply command is safe yet.

- For a managed candidate, publish to a fresh ticket output using the command in `BIM-SITE-PUBLICATION.md`; run acceptance against that exact output and bind the resulting receipt digest. The current `pages-install.ts CANDIDATE CHECKOUT BASELINE RECEIPT_SHA256 --check` is only a clean historical-baseline check and will refuse this checkout. Extend its existing transaction to a reviewed current snapshot, with a retained-tree plan and protected metadata, before considering `--apply`.
- For a 1228-format candidate, run `SEMIO_LANGUAGE=en repo tools exec bun -- <ticket>/site/finish-1228.mjs <snapshot> <bundle> <fresh-ticket-deploy>` only on a fresh output, then run all acceptance checks on the exact finished tree. The finisher deletes entries in its output and must never target the checkout. Bind acceptance to a complete candidate inventory and to the actual preceding release used to build the worker; prepare a format-specific validated transaction preserving the four current trees. No such adapter or acceptance-pinned candidate exists yet.
- In either route, compare the pinned candidate and checkout again under the lock, stage, verify staged bytes, execute the repository's recoverable static-site transaction, and reverify the final inventory and preserved trees. Rehearse interrupted installation and recovery on disposable fixtures before using the real checkout. Never write Git state as part of this route.

## Lightweight rehearsal

`SEMIO_LANGUAGE=en repo tools exec --light node -- <ticket>/pages-guard-rehearsal.test.mjs` exited 0 (run `20261229T113200682Z-94893-1zbb9c`) and printed:

`PASS: HEAD, exact inventory, metadata, path aliases and retained-tree collision refusals`

The synthetic guard checks changed HEAD, modified/missing/extra files, metadata changes, path alias/traversal, missing trees, retained-tree additions and differing collisions. It does not enumerate the real checkout, capture its index, perform installation, bind acceptance or test transaction recovery; it is a rehearsal, not an installer. No Chromium, Pages write, or heavy job ran.
