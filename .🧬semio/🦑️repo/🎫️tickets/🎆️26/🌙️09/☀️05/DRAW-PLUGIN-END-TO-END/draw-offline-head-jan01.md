# Draw offline worker HEAD metadata

The offline worker previously routed HEAD through the same verified body lookup and download as GET. A HEAD probe for an uncached release file downloaded and cached the entire body before discarding it. The manifest route also returned its JSON body on HEAD.

HEAD now reads the worker's pinned release inventory and returns path-specific content type, byte length and range support when the representation has a fixed length. The manifest HEAD response is bodyless. These responses describe the admitted release and do not certify local payload availability. GET and range delivery continue to obtain verified bytes. A cold HEAD does not open a refill, write a cache entry, or mark offline preparation complete. Files with alternate decoded representations still omit an ambiguous length and range advertisement.

Chromium and WebKit reproduced two cold HEAD probes causing two origin GETs totalling 1,048,608 bytes in `20270101T135704007Z-73149-3jhyzf`. Both previously exposed a 583-byte manifest body in `20270101T135646681Z-69332-vybe0y`. After the change, both browsers observed zero HEAD-induced requests or cache writes and a bodyless manifest HEAD. They also confirmed that an uncached offline GET fails and a corrupt online GET is rejected and left uncached (`20270101T135730081Z-79221-hm655n`).

The startup and distribution suites passed 148 tests in `20270101T135730072Z-79222-k1xj9m`. The stage-and-run worker suite passed 32 tests in `20270101T135813665Z-89217-dqzis0`, including media ranges and storage failure. Its old corrupt-origin assertion now distinguishes metadata probes from verified payload reads. These measurements cover explicit HEAD requests. Complete background offline refill remains in the current release policy.

At the latest chain check `20270101T135822241Z-91449-m6wrfw`, the native build was still waiting for memory and the Rust regression was compiling dependencies. The Pages checkout still served its prior preview.
