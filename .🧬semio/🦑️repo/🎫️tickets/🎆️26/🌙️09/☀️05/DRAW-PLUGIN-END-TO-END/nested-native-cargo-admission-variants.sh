#!/bin/sh
# Inside one real native grant, runs the nested `repo cargo` with single variables removed or the working directory changed.
cd "$(dirname "$0")/../../../../../../.." || exit 2
export PATH="$HOME/.local/bin:$PATH"
c='repo cargo --store=shared --configuration=prototype -- locate-project 2>&1 | cut -c1-90 | tail -1'
echo "[all]"; sh -c "$c"
echo "[-PLAN]"; env -u SEMIO_HOST_CAPACITY_PLAN sh -c "$c"
echo "[-MARKS]"; env -u SEMIO_HOST_CAPACITY_PHASE_MARKS sh -c "$c"
echo "[+DIRECTORY=none]"; env SEMIO_HOST_CAPACITY_DIRECTORY= sh -c "$c"
echo "[-TOOL_REPO]"; env -u SEMIO_TOOL_REPO sh -c "$c"
