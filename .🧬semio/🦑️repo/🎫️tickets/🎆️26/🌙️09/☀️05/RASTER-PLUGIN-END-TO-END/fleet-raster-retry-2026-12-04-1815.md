# Raster Cross-Platform Retry, 18:15 UTC

The worker report was incomplete, but listed Linux g1-m04 ready with 102.28 GiB disk free and Windows g1-m05 working at dependencies stage 3/5 with a fresh heartbeat and 8.04 GiB free. Neither fact guarantees test capability or content-store admission.

Submitted bounded signed `repo fleet run --on any --platform=<platform> --seconds=90 test-file` requests for `✏️s/🧪️tests/🏘️plugin-composition/🖨️raster-decoded-image/🟦️.ts` on both platforms. This is the small language-neutral Raster decoded-image composition law, not a native Cargo suite. Windows refused `no worker could take the operation: test`. Linux refused before execution with content-store HTTP 507 for CAS `7bbd86c87b5bd93fcee193fb1806cfef2bd6dac8ba49c6987d328f9e527d6d59`: 9.91 GiB free at the 9.91 GiB hard reserve, with 5.73 GiB used against a 5.5 GiB cache-host cap.

Neither platform produced a signed test receipt or a test verdict. No cleanup, installation, or remote infrastructure change was attempted. Local repository run IDs: Linux `20261204T181552949Z-96216-l9z8hp`; Windows `20261204T181552942Z-96215-m5ysei`.
