#!/bin/zsh
T=${0:A:h}; cd /Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx || exit 1
env SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=3 -- test -p semio-s-artifact-stdio-xlsx-base --lib -- "$@" --nocapture --test-threads=1
