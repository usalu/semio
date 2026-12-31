# Natural save task lane

The shell natural save entry now publishes the document export lane. A language-neutral fixture drives a Vitest test through the actual shell entry point and checks task ownership, lane and cleanup on exporter refusal.

The test failed before the change with documentTransfer (run 20261230T163655001Z-31286-wdp1r8) and passed afterward (20261230T163721182Z-38499-hr159k).

The one-line lane change leaves the signal, owner validation, deferred resource continuation release and final cleanup untouched. The test exercises early refusal only; it does not verify active export, document-close races or deferred continuations dynamically.

The extended tests run a detached archive save through the actual shell scope and hold the media exporter in flight. They exercise cancellation and owner loss independently. Both check that the deferred continuation stays held during export, no download occurs, the continuation releases once and the task and transfer guard clear. All three tests passed in 20261230T164600762Z-10056-67paqo. Owner loss is simulated at the shell scope.

The Vite release-source policy now requires the production shell scope file. Both policy cases passed in 20261230T164600754Z-10057-jyy2zu.

The adjacent natural scope suite exposed a fixture that advertised detached byte references without the maximum required by the command schema. The fixture now supplies the same maximum as the archive reference contract tests so that the archive-identity path is exercised.

At 16:48 UTC the pinned native and frontend producers were waiting for host recovery. Staging, browser acceptance and promotion were waiting for their pinned inputs. The GitHub Pages directory still had the preview manifest.

Both full-suite attempts were interrupted by the host swap ceiling, including the one-worker rerun. The focused adjacent run 20261230T164927983Z-77917-s03yw4 passed all five selected cases, including detached archive identity, natural save ordering, owner retirement and preservation of the original filename.
