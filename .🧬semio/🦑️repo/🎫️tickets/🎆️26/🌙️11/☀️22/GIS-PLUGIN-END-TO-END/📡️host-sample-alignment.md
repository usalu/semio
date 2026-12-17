# Host Sample Alignment

The live host sampler still counted attached images on macOS and emitted `attachedImages` on every platform, despite the closed Host schema removing that field. Removed the obsolete probe, raw counter, and sample field; aligned the sampling fixture and tests with the closed contract.

A real mocked Darwin probe and reduction passed both the repository validator and Ajv, and both refused a sample with the removed field restored. The probe invoked only vm_stat and sysctl. The focused test command waited for scarce host capacity and was cancelled to avoid competing with the active build; its live tool promotion also reported an unrelated incomplete cache schema.
