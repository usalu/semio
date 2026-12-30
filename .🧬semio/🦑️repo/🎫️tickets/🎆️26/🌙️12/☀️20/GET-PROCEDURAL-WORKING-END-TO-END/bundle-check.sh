#!/bin/bash
# 🔁️ Builds the release trial and prints only its verdict: exit status, bundling error or the site findings. Usage: bundle-check.sh
cd "$(dirname "$0")" || exit 1; ./site-trial-release.sh > 🗑️generated/site-trial-release.run 2>&1; head -1 🗑️generated/site-trial-release.run
log=🗑️generated/site-trial-release.log; grep -A3 -E 'error during build|modules transformed' "$log" | cut -c1-700; grep -E '^(trial finding|first load|[0-9]+ files|Site catalog)|written,|left out|by-products' "$log" | cut -c1-300 | head -40
