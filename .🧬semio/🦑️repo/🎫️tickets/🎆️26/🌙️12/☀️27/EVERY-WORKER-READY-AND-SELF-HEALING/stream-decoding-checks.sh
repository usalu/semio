#!/bin/sh
# Its place in the hub queue goes to the live run that decides repeat-pause-stage; the tests of stream-decoding-stage are in stream-decoding-tests.sh.
exec sh "$(dirname "$0")/completion-live.sh"
