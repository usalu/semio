#!/bin/zsh
D="${0:A:h}"; G="${D:h}/🗑️generated/sonnet-model-catalog"
until [[ -f "$G/verdicts.before.index" ]] && grep -q "used-washbasin-vanity-broken" "$G/verdicts.before.index"; do sleep 10; done
TAG=before repo capacity run --memory=1500 --cpu=1 -- "$D/chain.sh"
