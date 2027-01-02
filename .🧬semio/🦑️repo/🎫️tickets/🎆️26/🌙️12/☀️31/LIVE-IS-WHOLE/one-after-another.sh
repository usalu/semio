#!/bin/zsh
# 🚶️ The large counts of live-is-whole, one after another, each with the hub's one place. Usage, from the checkout root: zsh one-after-another.sh
D=.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️31/LIVE-IS-WHOLE; G=$D/🗑️generated/sieve
P=(python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/hub-place.py" run live-is-whole)
say() { echo "== $1 $(date +%H:%M:%S)"; }
say "16 December: newer than git or older"; $P "16 December, which git text" 10 -- nice -n 10 python3 -I $D/was-it-newer-than-git.py
say "silent losses since 8 December"; $P "silent losses since 8 December" 15 -- nice -n 10 python3 -I $D/fell-back-after-a-sending.py 2026-12-08 $D/🗑️generated/fell-back.tsv
say "second stage, twelve Macs"; $P "sieve, second stage" 15 -- nice -n 10 python3 -I $D/sieve-second-stage.py $G/sieved.tsv $G/second-twelve.tsv
say "first stage, g1-m05 and g1-m15"; $P "sieve, g1-m05 and g1-m15" 40 -- nice -n 10 python3 -I $D/sieve-own-work.py $D/🗑️generated/back $G 17:30 g1-m05 g1-m15
say "second stage, g1-m05 and g1-m15"; $P "sieve, second stage, g1-m05" 10 -- nice -n 10 python3 -I $D/sieve-second-stage.py $G/sieved.tsv $G/second-m05-m15.tsv g1-m05 g1-m15
say "done"
