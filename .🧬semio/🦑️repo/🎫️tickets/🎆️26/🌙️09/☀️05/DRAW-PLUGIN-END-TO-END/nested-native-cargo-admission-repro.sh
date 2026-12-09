#!/bin/sh
# Mimics the nx task environment of a nested native `repo cargo`: runs the inner command under a real native capacity grant
# (SEMIO_HOST_CAPACITY_GRANT/PLAN/DIRECTORY/MARKS) plus the variables the nx plugin sets. Modes: clean | grant | grant-nx.
set -u
cd "$(dirname "$0")/../../../../../../.." || exit 2
export PATH="$HOME/.local/bin:$PATH"
mode="${1:-grant-nx}"
inner='env | grep -E "^SEMIO_(HOST|SCHEDULED|TOOL_REPO|BUILD_TOOL)" | cut -c1-80; repo cargo --store=shared --configuration=prototype -- locate-project 2>&1 | cut -c1-200 | tail -3'
case "$mode" in
 clean) sh -c "$inner" ;;
 grant) repo capacity run --operation=run --memory=1 -- sh -c "$inner" ;;
 grant-nx) repo capacity run --operation=run --memory=1 -- env SEMIO_BUILD_TOOL=nx SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_TASK_PROJECT=x SEMIO_TASK_TARGET=generate sh -c "$inner" ;;
esac
