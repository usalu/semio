#!/usr/bin/env bash
# Run only after the current repo launcher is promoted and shared build admission is coordinated.
# Each registered target obtains and verifies its own source/artifact authority.
set -euo pipefail
cd /home/deck/semio
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
export SEMIO_BUILD_MODE="${SEMIO_BUILD_MODE:-prototype}"
repo run @semio-tech/framework-plugin-web:support
repo run @semio-tech/puzzle-plugin:wasm
repo run semio-hub-puzzle-component:component
SEMIO_TEST_LEVEL=quick repo run @semio-tech/puzzle-plugin:test-guest-io
repo run @semio-tech/framework-os-dev:activate-puzzle2d-react-prototype
repo run @semio-tech/framework-os-dev:activate-puzzle3d-react-prototype
repo run @semio-tech/framework-os-dev:activate-puzzle5d-react-prototype
# Each target drives both en and de; these three targets provide six browser journeys.
repo run @semio-tech/puzzle-2d-rs:test-browser-time-travel
repo run @semio-tech/puzzle-3d-rs:test-browser-lifecycle
repo run @semio-tech/puzzle-5d-react:verify-lifecycle
