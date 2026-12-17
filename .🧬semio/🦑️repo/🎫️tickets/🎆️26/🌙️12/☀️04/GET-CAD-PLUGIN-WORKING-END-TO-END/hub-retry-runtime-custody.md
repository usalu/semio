# Hub retry runtime custody

Monitoring run `20261216T090332244Z-6239-zrrnoe`, requested held source `sha256:d937eb604b9ed6734a212824743dde2af00336f66b974f15b8bf73cd89983a43` at `/Users/ueli/.lv/o/3f08/s/source-2d2e2766`. The observed launcher chain was 6239 → 6241 → 6293 → 7598 → 7739; the last two command paths name the held source root. This is path evidence for the door, not evidence yet of Nx or compiler custody.

The graph advanced through inventory and membership to reading owners, then reported a controlled slice-worker handover after its 3,239 MB heap crossed a 2,274 MB threshold. Its replacement waited for host admission with a 1,237 MB minimum. At this observation no Nx, Cargo, or Hub child of the run had yet started. Monitoring continues; no process was started or stopped by this audit.

The replacement was admitted at 6,153 MB and resumed memo/owner inventory. Later the host warden held the worker briefly at danger for compressed ceiling and swap churn; the graph reported continuing in smaller waves, step 3 of 6, with a new 6,273 MB admission and another memo seed. This remains graph planning, not an Nx or compiler verdict.

A later smaller wave completed 566 of 566 owner reads, but the worker stopped reporting and the service resumed after warden danger at step 4 of 6. Another warden danger/swap hold then led to step 5 of 6; the next slice was admitted at 6,553 MB. No Nx or Cargo process had started at that point.

## Distinct held-root graph hosts

At 11:14 CET, host PID 11010 (lineage 1 → 10864 → 10979 → 11010; implementation `a8a398a3a35a6dc929a16ee6fa8ebaf8781998a9cdfb808d624b2ee55cac74e7`) had slice worker PID 1537 actively using approximately 2,362,832 KiB RSS and 159% CPU. Host PID 14226 (lineage 1 → 14065 → 14188 → 14226; implementation `0642a23f02296be9c376fd7e816ae8914a4b16c45e5d781f02b2b3caeac19b00`) had only its termination reaper as a direct child in this sample. Both hosts were launched from the same held root, but use distinct implementation identities.

The first-party host status frame was attempted over their observed Unix socket paths: `h-297a2e087301.sock` returned `ENOENT` and `h-a642f53249d7.sock` timed out. Thus clients, queued and in-flight work were not established; absence of a worker alone does not establish that the second host is stale or safe to retire. No process or service was changed. Raw bounded probe is in `.cache/f/runs/20261216T101403532Z-2416-7inf35/output.log`.

At approximately 11:24 CET the final graph wave reached owner round 1, but the plan was cancelled after critical host memory pressure lasted 6 seconds against its 5-second limit. The collector reported 5.85 GiB free on the root filesystem. The tracked launcher chain (PIDs 6239, 6241, 6293, 7598 and 7739) had exited when checked. No Nx or Cargo child was observed, so this run supplies no execution-stage custody verdict. The detailed output remains in `🗑️generated/authenticated-cad-retained-release-retry.log`.

## Warm exact retry

Run `20261216T102952481Z-24889-lfw0jc` passed graph planning and entered Nx source verification. Its inner held-root chain PIDs 24952 → 24981 → 45979 all had physical cwd `/Users/ueli/.lv/o/3f08/s/source-2d2e2766` by `lsof -d cwd`; PID 45979 was the managed `run os-hub-ts:test-authenticated-cad --configuration=release --parallel=1` loader. This establishes that preparation runs in the held root, but does not yet establish the working directory of a spawned Nx or Cargo child.

Nx PID 47148 was observed as a direct child of held loader PID 45979, executing `nx.js run os-hub-ts:test-authenticated-cad --configuration=release --parallel=1`. Its physical cwd was the exact held root `/Users/ueli/.lv/o/3f08/s/source-2d2e2766` by `lsof -d cwd`.

## Resident-seal fresh retry

Run `20261216T110647454Z-68974-6k9go4` captured consistent held digest `sha256:21afe764cede8d212df4dcc4094a35e94bf816a77c9ec32cd6b31f6a08f3ee91` at `/Users/ueli/.lv/o/3f08/s/source-2d2e2766`. Its held source retains the schema removal, canonical-edit widening method, Hub snapshot-origin validation, Cargo original-root authority projection, graph publication source-root fallback, scoped dependency read and resident group repin. Inner door PID 75416 ran sealed digest `806ae924bee368a12a46ef8a67da195eb82a707e4f250f1de333f8fed2996db0`; the sealed entry manifest includes the resident `SEMIO_HOST_SEAL` trampoline. The run passed pregraph dependency preparation, bound a graph service, and reached `graph.host.plan` inventory with a durable owner checkpoint. This is not a graph completion or CAD acceptance verdict.

## Wire-aligned retry

Run `20261216T112257798Z-87188-bjx70u` captured consistent held digest `sha256:c805ef7b514346d62aa9de49f749ee147431f4c0b813103424decfa6ada1983d`. Its held `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml` contains the exact required protocol digest `9455871f95dcafc6946edcabeab3d9cd5b35151c7ebf6cb7800f1896e030f6e4`. The run passed pregraph dependency preparation, bound the graph service and began seeding owner facts from memo. This verifies neither native scheduler compilation nor acceptance completion.

The c805 retry's graph returned and launched actual Nx PID 95266 as a child of held task loader PID 93331, command `nx.js run os-hub-ts:test-authenticated-cad --configuration=release --parallel=1`. `lsof -d cwd` showed both processes physically in `/Users/ueli/.lv/o/3f08/s/source-2d2e2766`. This establishes Nx working-directory custody, not scenario or Cargo completion.

The c805 Nx run completed `@semio-tech/assets:build:release`; direct executor PID 98528 also had the held source root as physical cwd. Further tasks and authenticated scenario remained pending at observation.

A subsequent Nx executor PID 99465 had held-root cwd; its plugin script PID 99864 had cwd `/Users/ueli/.lv/o/3f08/s/source-2d2e2766/🧰️framework` by `lsof`. This was a dependency task, not the authenticated scenario.
