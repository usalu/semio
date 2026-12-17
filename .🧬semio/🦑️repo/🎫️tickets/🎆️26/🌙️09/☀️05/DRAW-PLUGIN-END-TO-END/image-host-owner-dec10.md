# Original Media Host Ownership Candidate

The mounted ordinary plugin handle already exposes the OriginalMedia exchange. It captures the actor activation and document binding, checks the loan document when a scoped document exists, serializes crossings against the actor and document turn, and stops when the binding or activation retires. The shell effect previously selected that handle by plugin ID without comparing it to the captured effect owner, unlike the ordinary selected-file path.

`image-host-owner-candidate.patch` stages the matching handle, plugin, instance and current-owner checks before exchange creation. It leaves the signed browser-actor refusal unchanged. `image-host-capability.test.ts` now checks a stale owner, a replaced handle, wrong plugin and wrong instance, as well as an exact owner reaching the existing exchange. The regression case targets the live source and should fail until the patch is applied in a safe overlay.

The focused Bun test was requested through `repo tools exec bun` but did not start: the capacity gate reported insufficient memory while the MCP staging build and other work occupied the machine. Its queue entry was cancelled. No test result or mounted guest result is claimed, and no production source was changed.

The staged Draw owner still chooses PNG or JPEG from the transmitted MIME alone. Empty browser MIME is sent as `application/octet-stream`; format detection, JPEG behavior, exact allocator receipts, cancellation and close need native validation before routing the live picker. This owner check alone does not establish a guest-visible completed image operation.
