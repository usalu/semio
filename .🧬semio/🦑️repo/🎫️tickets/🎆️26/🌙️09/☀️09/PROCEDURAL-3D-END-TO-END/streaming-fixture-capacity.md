# Streaming Fixture Capacity

The streaming stub fixture requests four actual compiler slots through `withCompilerCapacityConsumptionV1`. Its `physicalBytes` value of 32 GiB is a simulation input, while the managed test-file parent grant and unit or pass growth use real host custody. The test asserts streaming across profiles, same-profile ordering and stage-writer custody; other cases assert fleet and local concurrent jobs.

The stub accepts driver options including `tokens`, `physicalBytes`, `localJobs`, `unitGrowth` and `parentGrowth`, but its actual capacity closure fixes its request to the shared fixture token count. Smaller tokens or a smaller simulated host alone do not prove a smaller physical peak and may change concurrency assertions. Existing parent-growth tests use synthetic ledger rows and injected ports; they test decisions but do not prove real host admission.

No existing scoped interface establishes a small genuine physical booking for the complete suite. Run the authentic suite when sufficient host capacity is available. A separately designed split could use an actually measured bounded stub workload with a real small reservation and at least two slots for overlap, alongside the full custody suite; it must retain actual admission, cancellation and staging evidence. No run or process was changed in this review.
