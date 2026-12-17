# Funded compiler mount observation

A fresh dedicated compiler mount cannot derive its geometry from a receipt it has not published. The previous verifier compared the funded child against the 96 GiB receipt-less default as if that default were a live receipt and called a missing mounted receipt helper.

The verifier accepts the issued child's geometry before publication when it is below the declaration ceiling, follows the authored allocation quantum, and leaves room for a workspace and artifact. It keeps both the original Rust writer and funded sibling writer and rechecks the kernel's image and mount identities and case mode. Any present receipt must pin the same geometry. A malformed receipt or a different published geometry fails closed.

The mounted observer uses the same held funded image and exact staged receipt as detached capture. While mounted, block allocation can change within the original funded cap. The observer still checks the exact backing identity, charged allocation, receipt bytes and stable descriptor; detached capture still requires the staged allocation measurement.

- The former geometry rule and mounted allocation read failed the new cases in 20261217T090425635Z-4300-b6hbgt.
- Four focused Bun tests and 505 assertions passed in 20261217T090523555Z-5215-adm229, with SQLite and schema checks. They use actual temporary backing/receipt files, synthetic kernel inventories and fake mount operation ports.
- Fresh funded allocation issuance, the real mount and publication transaction, case-sensitive backing on this Mac, and the signed release remain pending. A mount observation does not authorize mounting or publication.

## Private mounted candidate

The previous verifier read the published directory selector and then required that path to be the exact funded sibling mount followed by `r`. The current machine-state path rule names a different path. The earlier mounted fixture had replaced the real layout check with a stub, hiding the conflict.

The verifier now obtains the private mount path directly from the funded Native placement projection. It retains the original Rust writer and the funded sibling writer. The inner receipt is checked twice after observing the actual APFS mount, inside the original reservation’s read custody. A different or malformed geometry, or a receipt that changes between the two observations, refuses the candidate. The original staging receipt and exact kernel association are rechecked.

The fixture uses the real sibling-layout validator against a private candidate and leaves the published selector unset. The exact candidate failed on the previous code in 20261217T093608046Z-34390-nt6klr. Three tests with 435 assertions passed after the change in 20261217T093722843Z-35871-zz3ay1. The actual production module loaded in 20261217T093753576Z-36458-226ybf. The tests used simulated mount and custody observations.

The replacement still needs a stable publication lease across candidate paths, a parent and sibling proof that survives through durable acceptance, and a reader guard that pins the approved outer mount for the lifetime of the compiler process. The persistent creator’s private mounted-before-reader hook can supply the candidate observation. Publication and retirement must share the same recovery authority. [Canonical placement audit](funded-compiler-canonical-placement-audit.md) · [Shared selector boundary](funded-compiler-machine-placement.md)

## Funded storage gateway

The detached compiler claim and mounted verification now share the same allocation geometry predicate. The original Rust writer stays bound to the backing declared before candidate publication. The staged claim’s real-lease test checks that accepted cleanup retains both writers and that the claim expires. The exact accepted claim failed before these changes in 20261217T094102291Z-39769-k7jjfv. All 17 substrate tests passed with 1,905 assertions in 20261217T094451225Z-43373-elpbs0. The suite uses a short test directory so actual claim filenames stay within the project’s 256-character path constraint.

The platform storage gate forwards both private callbacks only to a backend that declares the mounted lifecycle operation. The directory backend rejects the request before opening a child. The prior route ignored the callbacks. Four cases reproduced that defect in 20261217T094649316Z-45228-vngr21. All six gateway cases passed with the SQLite oracle in 20261217T094724403Z-45749-0uh46x.

The creator pins the staged digest and file identity before reader handoff. Recovery verifies it against the original allocation and exact sibling writer. Its private mounted hook runs after the owned device inspection and before reader acknowledgement. Both callbacks receive the reservation issuance plus the usable, expiring writer control. [Crash custody](funded-native-stage-crash-custody.md) · [Mounted hook](funded-native-mounted-verification-hook.md) · [Writer control](funded-native-writer-control.md)

The production import in 20261217T094809714Z-46370-kygu36 refused the mounted-image lookup. The live catalog and builtin composition register only directory-partition. The mounted adapter source contains the capability but lacks an authenticated Darwin setup route that can mint its required persistent parent. A directory-backed parent cannot satisfy that custody. Enable a purpose-specific parent owner before issuing the compiler callbacks. Keep the durable placement commit behind the stable publication lease until the funded transaction accepts the backing. [Stage port](funded-compiler-stage-port.md)

