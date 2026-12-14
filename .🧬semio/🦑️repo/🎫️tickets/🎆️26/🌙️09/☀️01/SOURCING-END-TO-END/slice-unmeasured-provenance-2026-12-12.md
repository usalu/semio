# Slice Unmeasured Booking Provenance — 2026-12-12

The missing function is present, identically, in three local fleet entry code seals. Seals `371d79059f48e0a13e1104241eebc4192cac48b7b78315db8bcd5831cdd3c298` and `44e54be8b17ebdf35632015261956a3e8878007b772dd43087ba52fb79985eea` list the limit module at SHA-256 `781a32410af4a4236f5c02e75ccef63925a8a817170915ee479d91811b5b912b`; seal `958e4cd12feb71fab1f10ec42aed63a02ea72b9342e9c0e1002424e83f7d0a56` lists a different module at `256727ff07ecbd39b96f09edee4a004972f54e228b272aa72ff2158e8ea7cc4d`. Each file was independently hashed and matches its sealed.json entry. Files are under `~/Library/Application Support/semio/fleet/entry/code/<seal>/files/` followed by the live limit module path.

The authored function is:

```js
export function sliceUnmeasuredBookingV1({unmeasuredMegabytes,availableMegabytes,reserveMegabytes=0,shareBasisPoints=10000}){
 if(availableMegabytes===undefined||!Number.isFinite(availableMegabytes))return unmeasuredMegabytes;
 return Math.min(unmeasuredMegabytes,Math.max(0,Math.floor((availableMegabytes-reserveMegabytes)*shareBasisPoints/10000)));
}
```

Its docstring states that an unmeasured load books its declared guess capped by its share of free memory above the reserve, and uses the guess when free memory is unknown. The seals do not include the live caller, so they establish prior authored behavior, not an exact caller-generation match. The six local fleet seals examined have no declaration for this symbol in their limit declarations.

The four retained source cuts and three retained sealed trees under `~/.lv/o/3f08` had the same limit hash as the live pre-edit module, `ac010df84514eed1ed2f12f7991c41c09ee462f583de9087b26b8b92364ad18c`, with no symbol. The December 11 pre-replay workspace, delta, and all-conflict custody archives contained no occurrence of the symbol; the 392-file conflict inventory names only the displaced limit declaration, not its implementation. A resident-subtree search found no separate current test or oracle. No source was changed in this search.
