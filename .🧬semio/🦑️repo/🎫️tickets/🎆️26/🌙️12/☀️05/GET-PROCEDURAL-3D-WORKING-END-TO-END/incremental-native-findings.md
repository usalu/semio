# Native Incremental Evaluation Findings

The incremental fixture took an evaluation baseline immediately after `FlowHost::evaluate`, while baseline publication is a funded incremental operation. The host's own unit fixture settles this publication before taking a baseline lease. The fixture now advances publication before each lease capture, including each step of the burst.

The preview fixture released every producer geometry claim after convergence by passing an empty handle list to `retain_geometry_handles`. It now retains the handles in the converged evaluation, matching the example geometry harness. The previous call could evict the baseline solid before tessellation.

The existing failing incremental laws exercise both corrections. Rebuild and rerun are required to confirm them; the existing binary predates these changes.
