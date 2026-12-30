#!/bin/sh
# usage: android-live-test.sh; starts the gateway's device test server, runs the app's live tests against it, stops it.
exec python3 -I "$(dirname "$0")/android-live-test.py"
