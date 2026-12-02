# Funded revision frame pages

The staged pinned original revision cursor uses fixed 16-slot frame pages. Growth links a new empty page and keeps all initialized frame addresses stable. When the frontier needs another page it reports the capacity demand. Returning an empty page can require its own release turn, including cancellation after reservation and before the first frame is placed. The close path retires original frame headers child-first, releases empty backing pages, then transfers original source and path ownership.

The isolated native harness passed five tests. The independent Python XML oracle matched eight address cases. A depth-300 pinned run used at least 19 pages and balanced exact logical reservation and release bytes. The harness also exercised cancellation and the reserved unused page.

The stage measures the size of the Rust page layout. StepContext-backed reservation, recoverable allocation failure, actual issuer provenance, and wiring into the production mounted editor remain implementation gates. The staged typed Store adapter currently exercises API-shaped stubs.
