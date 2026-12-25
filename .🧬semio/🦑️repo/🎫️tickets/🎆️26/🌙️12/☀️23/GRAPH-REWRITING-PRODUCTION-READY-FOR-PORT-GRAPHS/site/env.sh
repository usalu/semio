# 🌱️ Sourced: the environment of every site step in this site's own TypeScript copy and state, over the pipeline shared with the GIS site.
here="$(cd "$(dirname "$0")" && pwd)"; live="${here%%/.🧬semio/*}"
export GIS_COPY="$HOME/.g/rewrite" GIS_STATE="$HOME/.g/rewrite-state" SEMIO_STATIC_SITE=1
. "$here/../../GIS-PLUGIN-PRODUCTION-READY/site/env.sh"
