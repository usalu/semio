#!/bin/sh
while kill -0 $(cat .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-infra/pid-generated) 2>/dev/null; do sleep 20; done
for t in @semio-tech/framework-os-shell-rs:typegen @semio-tech/framework-os:generate-wgpu @semio-tech/s-dev-composition:generate @semio-tech/s-dev-composition:generate-stdio-format-claims @semio-tech/ui-styling-tokens:generate; do
  s=$(date +%s); echo "== $t"; repo capacity run --memory=3072 --language=en -- repo run "$t" --language=en; echo "== $t exit $? in $(( $(date +%s) - s )) s"
done
