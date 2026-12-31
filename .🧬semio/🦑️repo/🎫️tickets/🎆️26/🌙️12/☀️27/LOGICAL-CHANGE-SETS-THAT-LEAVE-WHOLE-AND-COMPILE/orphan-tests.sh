#!/bin/sh
# usage: through hub-slot.py. Types of the orphan image sweep; its tests run on g1-m16.
cd "${0%/.🧬semio/*}" || exit 9
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/orphan-images-known-holders-stage; echo "orphan-images-known-holders TYPES EXIT $?"
