#!/bin/bash
# 🧪️ Trial site build from the source copy with the shell-next patches, through the root route `site procedural`: no project graph, its own grants. Usage: site-trial.sh [component]... (output: 🗑️generated/site-trial, log: 🗑️generated/site-trial.log)
ticket="$(cd "$(dirname "$0")" && pwd)"; cd "$ticket/../../../../../../.." || exit 1
# A ticket scratch folder is too long for the patch overlay (256 characters), so the site script uses the temporary directory.
unset SEMIO_TICKET_DIR
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_OWNED_SOURCE_SNAPSHOT="${SITE_CAPTURE:-/Users/ueli/.l/3f08/c/194f6609cf16}" SEMIO_SITE_PATCHES="${SITE_PATCHES-$ticket/shell-next}"
repo ./📜️script.ts site procedural trial "$ticket/🗑️generated/${SITE_OUT:-site-trial}" "$@" > "$ticket/🗑️generated/${SITE_OUT:-site-trial}.log" 2>&1
status=$?; echo "exit $status"; grep -v '^\[capacity\] waiting\|^Waiting\|^\[script\]' "$ticket/🗑️generated/${SITE_OUT:-site-trial}.log" | tail -30 | cut -c1-600; exit $status
