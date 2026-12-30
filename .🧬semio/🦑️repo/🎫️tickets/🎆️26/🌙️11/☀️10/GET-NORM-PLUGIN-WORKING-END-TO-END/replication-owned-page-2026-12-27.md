# Replication owned-page source

The live command ingress declares `📥️owned-page/🦀️.rs`, which was absent from live source and all locally available sealed cuts. Its existing paid-allocation unit test specifies source page capture and command sealing: a refused grant must retain the original input, a successful transfer must preserve the page allocation pointer and not allocate, and eventual retirement must release the original page and page-set spine.

The newly authored module implements the existing test's capture/seal demand and effect APIs using the actual parent page-set validation and sealed-command construction. It checks slot/byte and command shape before handoff, performs Work before moving either original, preserves the page backing and returns actual metadata progress. The peer command-page implementation was not edited.

The real owner compiled and executed in a small standalone Rust harness importing that file with mocked surrounding types and effect behavior; denied copy/work preserve inputs and funded moves preserve the pointer (runs `20261227T074953616Z-9818-cumhyy` and `20261227T075007328Z-10375-xn6i24`). The existing real allocator/custody test and full replication crate have not been compiled or run, so exact production effect accounting still requires that test.
