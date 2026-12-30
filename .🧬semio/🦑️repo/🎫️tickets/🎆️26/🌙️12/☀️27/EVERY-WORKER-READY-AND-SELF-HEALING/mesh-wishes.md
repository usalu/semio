# Wishes for the next mesh program (each needs the user's yes, none is built)

1. **A reading verb that answers checksums without the content** (`digests`: `{paths}` in, path, size, write time, sha256 out; a few thousand paths per call, same path rules as `read`).
   Why, measured 29 December, 00:15 to 01:15: to find unsent work on m01, m02 and m06, about 90,000 files had the size of live but another write time. `read` sends at most 200 files or 3 MB per call, always with the content. For m02 that is about 23,600 files, for m06 about 45,000 (418 MB of them likely own by the first rule). One call takes 20 to 60 s on the busy hub. Without the content the same question would need about 5 to 25 calls per machine.
2. **`status` names the start time of the sync and its ground** (`publishGround`), so that a machine that only receives is seen with one question.
3. **Fewer copies of answers on the asked machine:** every answer is kept there as a record. On a disk that is nearly full, reading makes it fuller.
4. **`read` answers a part of a file** (`from`, `length`), so that files above 1 MB can be fetched in pieces. Asked for by the main session, 29 December. Today they are refused as too large; on m03 that concerns 26 drawings that, as far as change-sets can see, exist nowhere else. On m08 27 set-aside texts (the ones looked at are versions of a `Cargo.lock`).
