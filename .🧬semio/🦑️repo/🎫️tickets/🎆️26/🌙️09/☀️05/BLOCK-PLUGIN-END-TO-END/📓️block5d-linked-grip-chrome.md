# Block 5D linked grip browser journey

The authored forest example declares one grip with canonical selection identity `grip:g0`. The plan projects the grip to `[2.9850125, -0.2995003]`, while the World scene projects its authored position `[4.05, 4.68, 3]`. The independent gl-matrix rotation, canonical fixture and actual DSL agree (`20261227T104759860Z-2133-0zskje`). The managed Bun parser accepted the scenario source in that run.

The optional `linked-grip` Pages scenario starts a clean Chrome document at the real example, waits for both canvases, and checks the authored World marker's canonical ID, coordinates, direction and radius. It pans the plan from the authored camera to the origin and uses a real pointer to select the grip. The document tree must report the canonical row selected and the guest World selection must acknowledge the same grip. The test only runs after the basic site proof and has not run against a Block candidate yet.

If it fails after a successful basic proof, preserve the observed camera and plan bounds, the tree row state, and the World marker and guest selection attributes. Confirm the plan pointer coordinates before interpreting a missing World acknowledgement. The fixture verifies the input coordinates and expected domain identity and does not execute the application's guest projection or its selection state.
