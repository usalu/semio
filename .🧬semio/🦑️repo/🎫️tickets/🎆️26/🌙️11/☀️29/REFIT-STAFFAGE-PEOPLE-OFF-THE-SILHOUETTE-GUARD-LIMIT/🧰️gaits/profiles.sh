#!/bin/zsh
# 📈️ Several profiles inside the grant of its caller: profiles.sh "<id|file> <clip> <samples> [from] [to]"… runs `profile.ts` for each quoted argument list.
source "${0:A:h}/env.sh"
for spec in "$@"; do echo "#### $spec"; zsh "$A/run.sh" "$G/profile.ts" ${=spec} 2>&1 | cut -c1-330; done
