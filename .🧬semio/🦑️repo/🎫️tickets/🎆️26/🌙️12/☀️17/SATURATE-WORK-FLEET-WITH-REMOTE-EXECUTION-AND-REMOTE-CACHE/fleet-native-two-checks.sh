#!/bin/bash
cd /Users/ueli/Documents/semio
T="$(dirname "$0")"; G="$T/🗑️generated"
stamp(){ echo "$(date +%T) head=$(git rev-parse --short HEAD) lock=$(shasum -a 256 Cargo.lock | cut -c1-12) changed=$(git status --porcelain | wc -l | tr -d ' ')"; }
stamp
bash "$T/fleet-native-guarded-check.sh" "$G/ng-custody.log" repo cargo --store=shared --configuration=prototype --parallelism=4 -- check --locked -p semio-framework-repo-cache-custody
stamp
bash "$T/fleet-native-guarded-check.sh" "$G/ng-cli.log" repo cargo --store=shared --configuration=prototype --parallelism=4 -- check --locked --bins --keep-going -p semio-framework-repo-cli
stamp
