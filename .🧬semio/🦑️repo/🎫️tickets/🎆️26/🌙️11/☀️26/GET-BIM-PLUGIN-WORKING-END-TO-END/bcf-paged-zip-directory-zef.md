# BCF Paged ZIP Directory

Private stage zef-paged-zip-directory is based on zee-house-bcf-archive-queue, inventory 951b432c16f7f551eb8ef006f7ee7ffa02598834b9ab505571544a5f68c3389c. Its normalized updates.json pins ZIP, archive adapter, framework test, IFC helper and editor test postimages.

IssuedZipDirectory now owns PagedList<IssuedDeflatedCentral, N> instead of a fixed N-element frame. It admits a constant-sized owner, supports N through the existing ZIP32 maximum of 65,534, reserves capacity under the original allocation effect, adopts one original record only after reservation, pays the indexed read path for directory bytes, and returns records before releasing empty pages. close_demand exposes the actual next pop or page release requirement. A successful reserve may return progress while the donor remains present; the archive adapter checks actual donor consumption before marking the entry complete.

The successor also carries the source-bound early entry-offset guard. Staged tests cover small and maximum-frame admission, two-entry order and cancellation, 257-entry multi-page ordinary ZIP equality and release, and a wrong-offset rejection. No compiler or test was run under the current resource restriction. Third-party parsing and the mounted multi-entry route remain unverified. Returned Arc name witnesses require the caller to drive ArcLease controlled retirement.
