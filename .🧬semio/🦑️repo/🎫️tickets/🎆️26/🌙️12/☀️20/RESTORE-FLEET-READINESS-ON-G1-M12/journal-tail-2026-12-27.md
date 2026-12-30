# Shared journal evidence for preserved local changes

The [batch checkpoint read](checkpoint-42.md) checksum-validated generation 8997 and located the exact persisted cursor map for 23 origins. Its current WAL was empty and unchanged. The effective saved row matched the earlier independently verified g1-server bytes for all 25 comparable paths. The checkpoint had 29 file rows, 27 queued rows and 13 targets absent from both. The queued rows explain why a local file observation alone is an unreliable replay base.

The [tail audit](journal-tail-audit.py) then read each origin's canonical `head.json`, scanned published bytes after its persisted cursor and checked both the segment identity and the final head reading. It used bounded read-only queries and retained exact target matches under the ticket's generated-output directory. The fixture reproduced the published-byte boundary, refused a split cursor or missing segment, and distinguished unchanged heads from a changed head. Fixture run `20261227T035507285Z-13434-y0u7vr`.

| Origin group | Published bytes examined | Events examined | Exact paths with events | Run |
| --- | ---: | ---: | ---: | --- |
| g1-m03, m04, m07, m10, m11 and m12 | 557,234 | 1,299 | 14 | `20261227T035507855Z-13494-3i10lu` |
| g1-server | 28,705,280 | 97,695 | 21 | `20261227T035534887Z-16464-pgon7y` |
| g1-m01, m02, m05, m06, m08, m09, m13 and m14 | 328 | 1 | 0 | `20261227T035554025Z-18593-a2h6ec` |
| g1-m15 through m22 | 139,542 | 329 | 0 | `20261227T035554021Z-18592-5p4k6y` |

Each group's published heads were unchanged on its second read. g1-m09 had no advertised head and its saved cursor was zero. The four groups were observed at different times. Their combined windows yielded 258 matching put events on 22 of the 42 paths. Of the 22 largest observed path HLCs, 11 still had the earlier checkpoint and peer hash. None matched either selected preserved local capture. A newer event can repeat content. These raw observations do not determine the accepted live winner, including causal, atomic group, retirement or conflict decisions. Aggregate run `20261227T035622005Z-21636-dd1idx`.

A common head recheck found 18 unchanged origins and five that had advanced. The two full-vector reads also differed from each other. A bounded incremental read from the previous ends for the five moving origins read another 22,000 bytes and 54 events, with nine additional puts on lockfiles already seen in the initial windows. Those five heads were unchanged on the second scoped read. The candidate `download-claims.ts` had no exact match in the additional window. Runs `20261227T035635269Z-23118-10kndd` and `20261227T035721466Z-28729-vc7px6`.

The initial combined scan rejected g1-m09's missing head. A later combined scan reached its 12-second bound during a segment metadata read. Scoped queries recovered the evidence without increasing the deadline or changing the mount. No write-capable replica instance was opened.

## Download claims store witness

The exact historical put for `download-claims.ts`, HLC `1797767828468-000035-g1-m04`, was read from g1-m04 segment 125, line 1932. Its line SHA-256 is `fc2cd04b1009047b5dfdae0e853df3e91217ed5f8cfb93a580fc008f2b83f59b`. The put contains the 5,370-byte digest independently confirmed at the advertised Git tip, on g1-server and in the local checkpoint. The retained journal had all 256 distinct members of its marked set together in segment 125. A separate bounded read rehashed the store's actual blob and matched the declared digest. Runs `20261227T035241668Z-95566-w78um8`, `20261227T035341368Z-3256-y42gse` and `20261227T035513944Z-14177-k7ssac`.

None of the four sampled post-checkpoint windows contained an exact path event for this candidate. This is stronger evidence for its historical base. The asynchronous windows and unresolved fold leave the current authoritative release decision open. No version was applied or published.
