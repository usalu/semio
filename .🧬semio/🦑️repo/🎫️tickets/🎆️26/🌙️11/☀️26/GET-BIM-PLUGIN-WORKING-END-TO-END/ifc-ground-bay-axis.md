# Original Ground Bay Axis

Private stage `🗑️generated/ifc-ground-bay-axis`, updates SHA-256 `28307068c0ab2f95d8ead89baea9798f0e4ed7dabd706179de74eefc00522ef7`, new child SHA-256 `b2f17a9fbb4e8b3169bd8c59e90a315f0006b7300b807b498bc766c9270e0101`. The stage requires the typed Ground body/profile and retains the actual Basement axis trim, original center/circle and typed endpoint receipts.

The producer compares the Ground source axis against the sealed original Basement axis and checks the exact prior writer rows and endpoint IDs. It reuses the actual original axis placement, then publishes a new circle immediately after the Ground body and a new Cartesian trim immediately after that circle. Historical #701 references #587 at radius 1.875 and #702 references #604/#605. A focused identity test checks that swapping endpoint IDs or reusing the wrong circle is refused.

The work quote conservatively adds existing body, shared circle and endpoint quotes, 512 arc work, two bounded decimal validations and fixed overhead. It is not a retained-capacity quote and no mounted maximum fuel has been measured. The upper owner must revalidate Ground source geometry and its separately retained openings each turn. Syntax parsing passed; no compilation or runtime test was run.
