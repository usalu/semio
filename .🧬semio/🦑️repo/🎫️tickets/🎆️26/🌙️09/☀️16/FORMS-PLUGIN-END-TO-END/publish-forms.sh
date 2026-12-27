#!/bin/sh
# 📤️ Stages the live Forms release after the browser journeys pass. Use --dry-run to inspect the publication.
here=$(cd "$(dirname "$0")" && pwd -P) || exit 2
exec repo "$here/publish-forms.ts" "$@"
