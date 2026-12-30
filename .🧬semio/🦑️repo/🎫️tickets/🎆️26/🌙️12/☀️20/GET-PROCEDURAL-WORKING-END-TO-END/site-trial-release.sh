#!/bin/bash
# 🚀️ Tonight's complete site build from the sealed capture (channel 27, keeps documents) with the whole patch series of shell-release. Usage: site-trial-release.sh [component]... (output: 🗑️generated/site-tonight, override with SITE_OUT)
ticket="$(cd "$(dirname "$0")" && pwd)"
SITE_CAPTURE="${SITE_CAPTURE:-/Users/ueli/.l/3f08/c/7bc6452f715a}" SITE_PATCHES="${SITE_PATCHES-$ticket/shell-release}" SITE_OUT="${SITE_OUT:-site-tonight}" exec "$ticket/site-trial.sh" "$@"
