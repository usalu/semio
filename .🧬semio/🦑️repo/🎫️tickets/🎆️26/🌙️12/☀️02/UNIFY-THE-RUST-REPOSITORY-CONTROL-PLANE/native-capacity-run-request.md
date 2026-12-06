# Native Capacity Run Request Preparation

The existing public TypeScript body now invokes the same extracted preparation function used by the comparison. The normal single-flight, disk watermark, agent-session, host-gate transaction and child paths still own their effects. The new Rust library prepares the exact Request for those owners and projects a Plan using the job count accepted by the gate. That projection cannot acquire or inherit capacity.

The Rust boundary receives an issued request ID, the authorized invocation working directory and the environment’s policy priority. It interprets only the option portion. Raw OS arguments after the first boundary, including empty values and further option-shaped operands, remain in their original representation for scheduling and child construction.

Explicit memory yields a one-job retained reservation. CPU defaults to one. The requested operation becomes command except for interactive-service, which selects interactive priority and requires a fresh grant. Without explicit memory the authored operation policy decides fixed or per-job sizing. CPU is still validated in that case, and jobs only applies to task-shaped named requests. Named fixed plans preserve the separate fixed and per-job memory fields. The unit form remains with the existing measured-history owner. Ambiguous forms are left to the existing public parser.

The maintained neutral corpus covers all selected forms and verifies the actual retained parser, policy and plan with an independent Ajv schema check. Its successful wire rows are paired against the Rust library using the same actual repository policy.

## Verification

Three Rust tests passed under a normal 1024 MiB one-CPU capacity grant. One covered all 24 neutral cases and matched the retained TypeScript and independent Ajv validation on all 11 successful Request and Plan rows. Another preserved non-Unicode native operands through Command construction and kept the exact working directory and empty argument. The third refused invalid policy input and noncanonical issuer identities. The same test roots compiled for ARM64 Linux musl and x64 Windows GNU.

The locked platform source graph reports the request library at 4 files, 138,192 bytes and 303 active lines on macOS, Linux and Windows. All three are under the declared boundary. The crate adds no CLI source or registration edge.

After the retained preparation extraction, the actual macOS public runner in frozen 7b5d8a221ba3 passed English and German against separate physical gate stores. Each child saw a real retained 64 MiB one-CPU grant, the requested working directory, literal Unicode, empty and option-shaped arguments, separate streams, exit 7 and grant retirement. Active cancellation returned 130 and reaped the descendant. A satisfiable waiter cancelled with 130 before child start while its existing holder remained live, then ran to exit 7 after holder retirement. These are retained-route regression receipts. Public native admission remains a separate integration milestone.

The portable comparison uses verify-capacity-request-conformance.ts and the existing public gate fixture uses verify-capacity-run-public.py. The ten exact authored paths are in native-capacity-run-request-materials.txt. The ticket generated routes directory holds the document comparison, immutable public baseline receipt and platform source audits.
