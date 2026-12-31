#!/bin/bash
# 🚦️ run.sh <script> args…: one bun at a time under a capacity grant, started only while memory is calm
until [ "$(sysctl -n kern.memorystatus_vm_pressure_level)" = 1 ]; do sleep 5; done
here="$(cd "$(dirname "$0")" && pwd)"; script="$1"; shift
cd /Users/ueli/Documents/semio && exec repo tools exec bun -- "$here/$script" "$@"
