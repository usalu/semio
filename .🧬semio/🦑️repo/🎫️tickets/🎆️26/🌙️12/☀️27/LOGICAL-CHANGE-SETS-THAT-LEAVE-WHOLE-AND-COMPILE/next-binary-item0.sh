#!/bin/zsh
# usage: next-binary-item0.sh <log folder>; through hub-slot.py only: the Rust tests of the replica packages in the overlay of held-base-stage (build path check).
P=(); for p in engine tiers engine-ring engine-drift engine-refresh daemon journal; do P+=(-p semio-framework-replica-$p); done
exec zsh ${0:A:h}/next-binary-run.sh $1/item0.log repo stage cargo $HOME/.local/share/semio/held-base-stage --store=shared --configuration=prototype -- test --locked --no-fail-fast $P
