# Historical Digests in Host CAS

The host content-addressed store reported by `repo cache cas status` is `/Users/ueli/.cache/semio/cas`. A read-only check of its `v1/o/<first-two>/<remaining-digest>` object paths found none of the 18 historical held-back digests listed in `📝️held-back-unlocated.md`. This only excludes that specific object store and path layout at the time checked; it does not prove that the edits were lost or rule out other copies, intermediate saves, or equivalent later work.

The replica was still running and its reported incoming queue had fallen to 24,414 at the preceding status observation. No conflict or held-back version was reasserted.
