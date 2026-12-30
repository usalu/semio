# Resource-backed image owner retirement

The generic interpreter validated a resource-backed image against its current window and semantic node when accepting pages, but kept a completed blob URL or pending fetch when that owner changed. The mounted ImageView test reproduced both the old picture staying visible and the old fetch remaining active after window change. The same issue reproduced when the local document owner object changed or retired without changing the window or resource key.

A resource image reader now belongs to the exact local document owner lifetime, window, semantic node and resource. Owner replacement or retirement remounts the reader, aborts the old fetch and revokes its blob URL; an unowned image shows no false pending progress. Same-owner page updates keep the reader and complete normally. A replacement owner with the same textual identity starts its own read.

The neutral fixture uses a real PNG independently checked by Sharp. The mounted test covers window, node, same-ID document replacement and retirement before and after decode, late replies, exact revocation, same-owner rerenders, and a two-page resource. The fetch and object URL are scripted; this is not a real browser decode. Ticket image-window-owner.vitest.ts via repo tools exec --light vitest: 10 passed.

Route boundary: current glTF inspector thumbnails call image_with_source, which sends inline or retained source; no call from that inspector to WindowResourceRequests.image was found. The fixed generic resource-backed route is used by the forms answering renderer. These tests do not establish that the current glTF inspector reaches this route. No native build or release browser was run.
