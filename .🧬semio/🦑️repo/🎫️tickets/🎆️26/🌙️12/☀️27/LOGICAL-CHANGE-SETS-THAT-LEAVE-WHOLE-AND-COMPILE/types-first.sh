#!/bin/sh
# usage: through hub-slot.py. Types of joined-receipt and the packed protocol; their tests run on g1-m16.
cd "${0%/.🧬semio/*}" || exit 9
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/joined-receipt-stage; echo "joined-receipt TYPES EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/m18-packed-protocol-stage; echo "m18-packed-protocol TYPES EXIT $?"
