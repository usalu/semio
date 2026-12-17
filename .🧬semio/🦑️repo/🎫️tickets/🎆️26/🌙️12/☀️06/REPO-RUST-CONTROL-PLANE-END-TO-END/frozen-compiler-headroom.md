# Frozen Release Compiler Recovery

The third attempt of frozen release run `20261216T043656348Z-32232-sp0m0k` stopped inside shared compiler headroom admission after observing 3.98 GiB against 4.00 GiB required. Earlier Warden cancellations happened in compiled units and were retried with the same managed lane. The final gate refusal happened before frontend/dispatcher linkage. The managed source holder released cut `a7be83fc35a4`, and neither alternate snapshot base retained the cut.

The producer first waits outside the image through `withCompilerImageAdmissionV1`. That path measures the requirement plus a small margin, closes unsuccessful image reads and can invoke cache relief or image maintenance. Once the producer consumes an admitted image, `withCompilerWorkspaceLifetimeV1` supplies `waitForHeadroom: false` to the inner shared writer. The inner call checks real headroom and releases the retained writer on failure. Waiting there would retain the admitted image while the maintenance needed to free it might require that same custody.

A safe retry releases the image and writer, retains the authenticated source cut independently, and starts the compiler attempt again through ordinary external admission. The current local CAS holds active unit-spool pins and is also used by the Warden and lookup service. Its parent directory age is unrelated to those active descendants. The approximately 982 MB CAS was retained. At 06:19:46 UTC the host and overlay reported approximately 4.83 GiB free, which illustrates that a transient refusal can clear after the active producer has unwound.

The direct installed alternative authenticated generation `53ec74f0dde0e4a1aa487e766fa29c5c2200d27a77b893897e322d99678559ab` and passed all seven public suites. The retained replay plan must still establish an authenticated current source cut, protect it through every attempt, and reuse only exact verified unit content. The previous cut cannot be recreated from its lane marker alone.

The live fleet readiness read at 06:26 showed zero eligible workers. The 21 reported constraints were 13 retired, five in setup, two without a record and one memory gate `20261216T062623780Z-13396-zfgzf0`. Local managed replay remains the current route.

### Reclaimed historical overlay image

The current checkout overlay policy selects `~/.lv.sparseimage`. The Dec 9 checkout policy at `2dab52f85178` selected `~/.lv.asif` for the same repo-owned overlay mount. The current source and the held current cut both select the sparse image. A physical attachment and descriptor check tied the live `~/.lv` mount to the sparse image. The historical ASIF had no attachment, no open descriptor, a single link, and no active handoff record `20261216T063035467Z-17067-dzatdj`.

After rechecking the backing identity and exact historical inode, only the detached ASIF file was removed. Host free space went from 2,547,838,976 to 23,289,147,392 bytes and the active checkout volume stayed mounted `20261216T063218674Z-18579-kat1o7`. The active global CAS, current backing, installed generation and fresh source holder were preserved. The fresh cut `4b5bf3683536` was staged using a separate source holder so that its lifetime extends across independent compiler attempts.

## Corrected release headroom

The corrected release's final frontend rustc remained active while host free space fell below 7 GiB. Four settled ticket-generated directories were checked against the current release, linkage, and private installation workflows. The December 9 stale installer store was an independent regular directory with 27 entries, no links and no current producer or consumer references `20261216T083544578Z-27855-6jdrhl`. An inode, device and timestamp recheck preceded removal of only that ticket-private generated store. Actual host free space increased by 227,016,704 bytes `20261216T083618448Z-28577-nggje9`. The current release, scoped source, previous installer tester, and shared caches remain under their existing owners.

## Competing source capture

The subsequent source capture `20261216T101413393Z-30095-u1py7q` copied 184,320 files and reported 1,769 MiB before the hard disk watermark. The current release linker was still running. Managed interruption ended the capture with exit 130. The exact capture parent and copy child had exited, and the partial staging directory still existed with its own physical identity `20261216T101852303Z-40409-4xw0wr`.

An identity and descriptor check verified the exact partial stage before removing it with descriptor-relative traversal. The retained release source `39c037a69e1d` and fallback source `aa78272b1dba` retained their identities. The free-space readings immediately before and after the operation were 2,872,827,904 and 2,479,669,248 bytes during concurrent host work `20261216T101910773Z-41752-d1rhli`. The stage deletion completed. Physical free space remained below the native release admission floor.

After the follow-on release completed, host free space measured 6,080,540,672 bytes and the overlay measured 6,080,094,208 bytes `20261216T103201676Z-71956-jbm2ph`. The unbuilt fallback source holder for `aa78272b1dba` released its lease normally `20261216T093222623Z-44593-1no739`. The authenticated release source `39c037a69e1d` remains held for the exact installer closure investigation. Source retention remains with the managed snapshot owner.

The managed replacement capture retired the two released old cuts and held source `bdd9b31b53ac` `20261216T103457550Z-75481-wrs29d`. Its 18 selected files authenticated against the recorded witness. The frozen lockfile bytes are the prior live record with one undeclared dependency edge removed. The owning manifest matched across the observation `20261216T104635024Z-88732-kf4s8s`.

The new archive observer verified a real hardlinked compiler member in the active release lane. The private form had a distinct inode and the content matched its authenticated sidecar and an independent Python SHA-256 `20261216T111754938Z-31869-es5lfm`, `20261216T111805379Z-32112-91ofmj`. The real installer root archive remained pending at that observation.

## Exact local recovery during q6

At 12:07:43 UTC, the local host and Rust mount reported 1.58 GiB free with the q6 installer witness idle. The VM allocation had grown from 3,221,225,472 to 5,368,709,120 bytes between the 11:53 and 12:08 observations. The shared source-image allocation was unchanged over that interval and the Rust backing allocation declined. This distinguishes system swap growth from archive staging. The Warden and ordinary release retry retained the active owners and the producer continued.

The closed, account-owned previous generated link at `🗑️generated/linked-1oofdct5/repo` was retired by inode and size under the ticket in `20261216T120827024Z-17395-q9xwuz`. The process descriptor check was empty. The deletion removed one 88,136,480-byte build artifact, while both authenticated release candidates and all active evidence were retained. No physical free-space change is attributed to the deletion. At 12:08:37 UTC, the q6 installer emitted its exact root archive row and the witness retained independent archive custody.
