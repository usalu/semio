#!/usr/bin/env bash
cd "$(dirname "$0")"
for i in 1 2 3; do
  bash wgpu-lane-flow-pipeline.sh > "🗑️generated/wgpu-lane-pipeline-r$i.out" 2>&1 && exit 0
  cp "🗑️generated/wgpu-lane-flow-native-build.log" "🗑️generated/wgpu-lane-flow-native-build-r$i.log" 2>/dev/null
  sleep 30
done
exit 1
