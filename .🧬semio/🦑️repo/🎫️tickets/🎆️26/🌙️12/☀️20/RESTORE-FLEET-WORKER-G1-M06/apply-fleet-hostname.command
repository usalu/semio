#!/bin/bash
cd /Users/ueli/Documents/semio || exit 1
exec env SEMIO_REPO_SELF_REINSTALL=off /Users/ueli/.local/share/semio/repo/g/1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066/repo fleet hostname apply
