#!/bin/sh
# usage: through hub-slot.py. Types of the small stages of 30 December.
cd "${0%/.🧬semio/*}" || exit 9
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/mutation-barrier-joined-stage; echo "mutation-barrier-joined TYPES EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/image-kick-and-retention-names-stage; echo "image-kick-and-retention-names TYPES EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/image-detach-census-limit-stage; echo "image-detach-census-limit TYPES EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/stalled-start-names-its-report-stage; echo "stalled-start-names-its-report TYPES EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/serve-instance-paths-stage; echo "serve-instance-paths TYPES EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/mcp-dependencies-load-stage; echo "mcp-dependencies-load TYPES EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/two-tests-follow-live-stage; echo "two-tests-follow-live TYPES EXIT $?"
nice -n 10 repo --language=en stage test $HOME/.local/share/semio/existing-lease-only-is-declared-stage -- "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/existing-mounted-guard.test.ts"; echo "existing-lease-only TESTS EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/existing-lease-only-is-declared-stage; echo "existing-lease-only TYPES EXIT $?"
