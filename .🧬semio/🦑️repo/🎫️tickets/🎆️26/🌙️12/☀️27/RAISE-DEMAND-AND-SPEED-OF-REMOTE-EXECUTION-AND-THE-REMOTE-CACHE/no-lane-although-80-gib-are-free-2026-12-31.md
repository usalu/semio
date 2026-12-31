# 🛤️ No compiler lane on g1-m21 although 80 GiB were free

31 December 2026, 01:27 to 01:55. From the code, the published records and one dry run of the declared clean-up (request 33dd4cb5991a).

| Number | Value |
|---|---|
| volume | 460.4 GiB |
| must stay free (17.5 % of the volume, at least 16, at most 64 GiB) | 64 GiB |
| free | 79.9 GiB |
| room for a new image | 15.9 GiB, 15 whole ones |
| image of the last lane there | 16.0 GiB |

Two rules block each other:
1. **The new lane** (`🏊️pool/🧩️image/🟦️.ts:84`) finds too little room for its learned need and asks for idle images to be cleared, but only until 4 GiB (`minimumBirthBytes`) lie above the floor. 15.9 are there already, so nothing is cleared, and the lane is refused. It waits without bound and tries again for ever.
2. **The declared clean-up** (`fleet collect --what=unit-cache,cache-images`) clears nothing either: "the host volume has at least its free-space reserve", 0 B.

So finished lanes are not counted for ever; they are only never cleared in this state. Every machine with between 4 GiB and one image of room above its floor gets there.

The size comes from the learned need of earlier lanes of the same flavour (inferred: 16 GiB, the size of tonight's images; the figure of the refused lane is not in the log).

`cargo carried` makes it frequent: `--fresh-lane` gives every job a new lane, 21 of 32 were held at 01:20.

**Corrected at 02:00:** a fresh lane is removed when its job releases it (agent, by reading). So the finished carried jobs of the night are probably NOT what takes the room; only jobs that ended without releasing would leave one. Whose the 21 lanes are is not known: no published record names them. The repair clears idle ones of ANYBODY, the largest first, as the present rule already does below its 4 GiB; what is lost is a warm cache, which is built again, never a source or a running build.

**Repairs**
- `a-new-lane-clears-what-it-needs-stage`: the lane clears idle images until its own need fits. Lanes in use, held or reserved are never touched; lanes without a claim go first, the largest first.
- Carried jobs sharing a lane: NOT without a native change. The lane is chosen in the Rust front by checkout, crates and configuration, so a carried job and a build of the checkout would get the same one, and two trees of one layout in one build folder take each other's units as fresh: a false green. `--fresh-lane` is what protects against that today and stays. Needed: a field in the request that gives carried jobs a key of their own (entered in `native-release-list.md`).
