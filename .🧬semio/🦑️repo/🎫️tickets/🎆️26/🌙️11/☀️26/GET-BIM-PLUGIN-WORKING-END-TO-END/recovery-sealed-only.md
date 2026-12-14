# Automatic disk reclaim and sealed source

During a managed standalone compile admission, host free space fell from 12.32 GiB to 8.5 GiB while the disk-reclaim phase log showed implementation promotion. The compile remained behind the 13.5 GiB hard physical reserve. Reporting promotion in the reclaim phase does not establish how many bytes the promotion consumed or the cause of the whole oscillation.

The live automatic collector launch path passes `SEMIO_CACHE_BACKGROUND=1` through a clean command environment. The sealed trampoline can select foreground or background promotion on source drift, even though its mode is sealed. A cache reclaim process should consume the last provisioned sealed generation so that relief does not depend on capturing or bootstrapping live source.

The ticket-only `recovery-sealed-only` patch at normalized SHA-256 `7fa899344356a6d1419e4ab3fcb3181113e9278e28ce05ded5bfd038975f1cc9` disables promotion by automatic `cache gc` in sealed mode and reuses an existing published door or partition group. A missing seal fails in the existing command failure path instead of bootstrapping one from disk reclaim. Foreground collection and explicit promotion still go through their normal paths. The two exact source postimages are in the normalized update set.

The pinned source ran with the repository's process fixture via a scoped Bun loader in `20261212T092418044Z-25508-yoqkaa`. It served the prior generation despite drift, made no seal in a cold fixture, and let a foreground GC subsequently promote. The same fixture failed on the live baseline in `20261212T092447509Z-25964-479mei` because baseline automatic GC actually promoted and served the changed generation. The fixture uses an isolated door rather than publishing or launching fleet kernels. Full partitioned execution, cross-platform validation and controlled Warden handover remain pending. No live framework files, running daemons or recovery evidence were changed.

[Exact runtime harness](verify-recovery-sealed-only.ts)
