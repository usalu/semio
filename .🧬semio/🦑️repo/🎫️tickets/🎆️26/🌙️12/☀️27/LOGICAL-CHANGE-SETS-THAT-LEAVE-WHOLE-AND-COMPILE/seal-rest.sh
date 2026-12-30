#!/bin/zsh
# seal-rest.sh <bins folder> <log folder>: every test of the finished binaries of the last build, outside the hub slot, in portions, each with its own log, under the capacity gate and the sandbox that refuses publications.
T=${0:A:h} bins=$1 LOGS=$2; mkdir -p $LOGS; export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never
cd /Users/ueli/Documents/semio
portion() { local log=$LOGS/$1.log directory=$2 file=$3; shift 3; repo capacity run --memory=${PORTION_MB:-2048} -- sandbox-exec -f "$T/no-publish.sb" zsh -c 'cd "$1" && shift && exec "$@"' portion $directory $file "$@" > $log 2>&1; echo "$1 $? $(grep -E '^test result' $log | tail -1) ${log##*/}"; }
while IFS=$'\t' read -r directory name file; do
 key=${file##*/}
 if [[ $name == scenarios ]]; then
  names=(${(f)"$(cd $directory && $file --list 2>/dev/null | sed -n 's/: test$//p')"})
  echo "scenarios listed: $#names"
  for (( start=1; start<=$#names; start+=36 )); do portion $key-$start $directory $file --exact ${names[start,start+35]} </dev/null; done
 else
  portion $key $directory $file </dev/null
 fi
done < $bins/list.tsv
