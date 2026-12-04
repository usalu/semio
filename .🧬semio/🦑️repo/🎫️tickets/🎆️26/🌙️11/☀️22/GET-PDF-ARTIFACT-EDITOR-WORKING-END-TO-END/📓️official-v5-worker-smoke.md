# Official V5 Worker Smoke

The requested bilingual official smoke targeted `http://127.0.0.1:51257/`, the V5 verified component receipt and instance `c628e2a105b7ab1c`. It used a managed 2048 MB request and wrote its progress to `🗑️generated/official-9363008fcc8d-worker-verified.log`. The official origin returned HTTP 200 while the request waited.

The request never admitted and Chromium never started. At 515 seconds it remained behind a 3072 MB request; at the coordinating owner’s instruction, only this queued launcher was interrupted to release the intermediate V5 run and allow the subsequent native V6 gate. There is no functional verdict or official worker receipt from this attempt. The official server was not touched by this request. The independent small dedicated-worker Chromium proof is recorded in `📓️worker-receipt-browser-regression.md` and does not establish the V5 product smoke.
