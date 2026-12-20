#!/bin/bash
# lists the processes that hold a file of the compiler image mount, with their parent chain root
M=/Users/ueli/Documents/semio/.cache/b/r/m
lsof -F pc +f -- "$M" 2>/dev/null | awk '/^p/{p=substr($0,2)} /^c/{print p, substr($0,2)}' | sort -u | while read pid name; do
  a=$pid; chain=""; while [ "$a" -gt 1 ] 2>/dev/null; do chain="$chain $a"; a=$(ps -o ppid= -p $a | tr -d ' '); [ -z "$a" ] && break; done
  echo "$pid $name |$chain"
done
