# 🐾️ Phone pets without a lane

## Behaviour

Phones are `PHONE_LAYOUT_QUERY`. There the course hands the pet layer `PHONE_PETS`: `reading` (the `reading` selectors of `🧬️schema/🪵️pet-perches`), `hand: false`, `capacity: 2`, `scale: 0.8`. Tablet and desktop get none of these.

- `reading` (new, `SurveyOptions` and `PetLayerProps`): every visible word and picture under the region is kept free, whatever tag holds it.
- `hand` (new, `PetLayerProps`): `false` means no touch pads and no press taken. Deeds from the settings still work.

## Open: needs the owner of `⚖️footer-and-forced-colors/🎨️.css`

`.course-app[data-bars="hidden"] > .pet-layer` should be:

```css
transform: translateY(var(--course-band-bottom));
transition-property: transform !important;
```

The survey measures relative to the layer's box, so a shift by exactly the footer's height keeps every pet on the footer line. Today's shift (`band + 2 × lane`) makes the next survey place pets back above the screen's bottom edge. The `!important` is needed because the pets stylesheet sets `.pet-layer { transition-property: none !important }`, so today's transition never runs.

## Unverified

No browser run. Access gate, follow, icon motion and text styles were read only; no change.
