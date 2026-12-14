# Ticket-local release frontend pin

The macOS adapter accepts optional `--native-frontend-id` with a full installed generation ID. It verifies the local pair's platform, closed fields, executable, frontend SHA-256 and `release-source.json` SHA-256. Only the command service receives the pin and expected hashes. The supervisor receipt and command service ProgramArguments retain their canonical logical `~/.local/bin/repo` argv. Immediately before process replacement the bridge verifies the same pair and expected hashes again, then sets the selected executable, `SEMIO_REPO_BINARY` and PATH for that command and descendants.

The adapter retains the existing snapshot and local-setup configuration alternatives, admits the prior unpinned command configuration as a transition, and retains the guard against replacing unrelated or active services. It does not register or restart a job merely by being edited. The installed frontend is never modified.

For the requested generation, the ID is `f367b29d342feb4d565f3855c61ea664d539d2525fa0bf3cbd57bf859e48d8d2`; its frontend is `c4892cd63ae91d52d20e65a0f3c395cf65b42b242e40ec3087c82cd1ba4149ce` and release-source is `f044ddb6026c2ab488e7e6cb5c235987320fc10eb29f338347a31b9c14c0a92d`. The unmodified real pair passed both Python validation and bridge validation `20261213T204618751Z-52973-vprhy1`.

The Python harness passed five tests in `20261213T204608758Z-52887-t61bdl`, including tampered pair, symlink, logical argv, existing variants, and simulated unrelated or active services. The Bun bridge test passed eight assertions in `20261213T204551566Z-52694-45pmw2`. The existing portable runner passed 16 tests in `20261213T204632677Z-53084-7o42nh`. The Python and Bun harnesses were red before implementation in `20261213T204438164Z-51964-rnw5g0` and `20261213T204523425Z-52471-3ycf75`. No real launchd registration, process replacement, build, signal or global launcher change was performed.

Changed ticket files `install-release-agent.py` and `exec-release-command.ts`; added `test-release-native-pin.py` and `test-release-native-pin.ts`.
