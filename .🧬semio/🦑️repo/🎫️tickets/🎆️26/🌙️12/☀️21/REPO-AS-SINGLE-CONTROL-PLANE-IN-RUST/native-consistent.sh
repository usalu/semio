#!/bin/sh
cd "/Users/ueli/Documents/semio" || exit 2
export TEST_SECONDS="${TEST_SECONDS:-300}"
S=/private/tmp/claude-501/s/021920679700/scratchpad; T=$(dirname "$0"); B=$S/native/debug/repo
L=$(JOBS=2 sh /private/tmp/claude-501/s/021920679700/scratchpad/ntc.sh native-consistent-test repo-library-build-graph repo-scheduler-identity repo-mcp repo-todos repo-cli repo-tool-report print-tectonic-custody repo-fleet-status-readers repo-cargo-broker repo-cargo-growth repo-test-file-plan repo-compiler-scheduler repo-dashboard-terminal replica-engine-persist replica-boundary replica-walk process-owned-child process-identity repo-cache-gc-reader repo-cache-gc-decision repo-cache-status repo-cache-custody repo-cli-cache-status-command repo-capacity-command repo-preflight-command repo-disk-admission repo-remote-cache-evidence)
echo "$L"; grep -q "could not compile" "$T/🗑️generated/native-consistent-test.log" && { echo "not compiled, no trial"; exit 1; }
[ -n "$(find "$B" -mmin -40)" ] || { echo "the binary was not rebuilt"; ls -lT "$B"; }
echo "== todo list"; for i in 1 2; do /usr/bin/time -p "$B" --language=en todo list > "$S/todo-new.$i" 2> "$S/todo-new.err"; echo "exit $? $(grep real "$S/todo-new.err")"; done; cmp -s "$S/todo-old.2" "$S/todo-new.2" && echo "same list"
echo "== direct run"; CARGO_NET_OFFLINE=true SEMIO_REPO_PROFILE=1 perl -e 'alarm 60; exec @ARGV' "$B" --language=en run @semio-tech/cargo-workspaces:members-verify --tool=semio > "$S/direct.out" 2> "$S/direct.err"; echo "exit $?"; tail -8 "$S/direct.out" | cut -c1-220; grep -E "repo-tool|direct-plan|direct" "$S/direct.err" | tail -10 | cut -c1-240; tail -4 "$S/direct.err" | cut -c1-240
