# Retained Fleet snapshot copy cost

The paired dashboard journeys measured up to 1,437.14 ms from the Fleet key to the first usable saved frame on the older standalone and 761.68 ms on the candidate. This interval covers sending the watch, starting the daemon's observation worker, reading and decoding the local saved projection, serializing and delivering it, and displaying the Fleet window. The fixture contains 384 origins with two 16-point series per origin. These end-to-end timings leave the cost of each interval open. [Paired retained results](dashboard-first-frame-tail.md)

The saved frame already bypasses the remote read and is delivered as refreshing. The cached-store integration check expects a later unavailable frame when the store cannot be read. The change preserves both messages and its first-paint projection. The reader moves the saved snapshot into the daemon channel after remembering its observation timestamp. This removes a deep clone of every origin and series. The control encoder writes JSON immediately after the reserved wire header in one buffer, then fills in the little-endian length. This removes the full-length copy from a separate JSON buffer. The encoder checks the encoded body against the 16 MiB protocol ceiling.

Three shared frame fixtures cover exact bytes for a control message, UTF-8 punctuation and text, and a null JSON value. An independent Python JSON and binary-header encoder passed the same fixtures. The Rust test also exercises a JSON scalar whose frame body reaches the 16 MiB ceiling and checks refusal of the next byte. [Independent framing check](verify-dashboard-control-frames.py)

Eight native daemon Fleet tests passed, including saved replay across restart, readiness previews, store recovery and unsubscribe. The exact Rust framing test passed against the independent vectors and the accepted and rejected size boundaries.

## Encoding comparison

Forty alternating encoding pairs compared the old two-buffer algorithm with the new encoder in the same pinned development wire library. Both produced identical 460,533-byte frames from an authored JSON payload modeled on the 384-origin fixture.

| Metric | Two buffers | Direct framing |
| --- | ---: | ---: |
| Peak live encoding allocation measured at the allocator | 984,821 bytes | 524,288 bytes |
| Capacity retained by the completed frame | 460,533 bytes | 524,288 bytes |
| Measured median encoding wall time | 26.443 ms | 27.672 ms |

Peak frame-buffer allocation fell 46.8 percent. A queued frame retained 63,755 bytes of excess vector capacity in this workload. The measured timings establish an allocation reduction and leave a latency benefit unproven. The benchmark measures the Rust encoder in isolation from socket delivery, snapshot decode and terminal painting. [Encoding measurements](🗑️generated/dashboard-control-frame-cost.json)

## Retained end-to-end comparison

Candidate standalone `b9ff3c264c42cd4d7c75f7925e5f735e13781869460b3456e342b860c2fb2931` and the preceding first-paint standalone `e710fe941fd24e19c79bf990886c71ba8349f564bc18f56a26cf515a8097bb46` each passed three alternating bilingual retained Fleet journeys. First Fleet medians were 321.50→181.29 ms EN and 299.67→214.58 ms DE. The maxima were 525.32→582.97 ms EN and 348.66→311.88 ms DE. The candidate's largest maintained keyboard operation was 41.58 ms EN and 35.38 ms DE, within the 125 ms bound. The one-minute load ranged from 21.54 to 22.85.

The new sample combines lower medians with mixed tail results. Three observations per language and executable leave the end-to-end timing effect uncertain. The allocation result is measured directly and the end-to-end journeys exercise the same saved-row, navigation and supervised-task behavior. [Retained comparison](🗑️generated/dashboard-fleet-copy-paired.json)
