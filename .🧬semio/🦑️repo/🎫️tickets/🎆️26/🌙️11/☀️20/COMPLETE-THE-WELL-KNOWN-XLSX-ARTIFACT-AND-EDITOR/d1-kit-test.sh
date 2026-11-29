#!/bin/zsh
cd /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/📦️packages/🦀️rust || exit 1
env SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=3 -- test --lib -- app_window_kits_tests "$@"
