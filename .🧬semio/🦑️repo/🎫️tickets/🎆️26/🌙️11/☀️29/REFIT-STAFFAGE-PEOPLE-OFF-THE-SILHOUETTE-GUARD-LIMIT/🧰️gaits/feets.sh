#!/bin/zsh
# 👣️ Several foot tables inside the grant of its caller: feets.sh "<id|file> <clip> <samples|keys> <anchor>…"… runs `feet.ts` for each quoted argument list.
source "${0:A:h}/env.sh"
for spec in "$@"; do echo "#### $spec"; zsh "$A/run.sh" "$G/feet.ts" ${=spec} 2>&1 | cut -c1-400; done
