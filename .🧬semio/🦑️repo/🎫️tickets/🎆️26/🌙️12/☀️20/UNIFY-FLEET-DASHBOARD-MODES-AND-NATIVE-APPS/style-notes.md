# Semio UI Style References

Canonical framework CSS is `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css`, with palette and font definitions in sibling `🎨️palette/🎨️.css`. Defaults: primary `#ff344f`, dark `#001117`, gray `#7b827d`, light `#f7f3e3`; sans Anta, serif Kelly Slab, mono Share Tech Mono; compact spacing 3.2px. Theme supplies separate light/dark chrome foreground, muted, accent, borders and active colors, with customizable CSS variables.

Shell reference: `🧱️elements/🖼️Panel/🟦️.tsx` and `🧱️elements/🪟️Window/🟦️.tsx` under the same UI module. Panels use compact stacked scrollable bodies, thin borders, resize handles and tab/tree structures rather than spacious marketing cards. `🌐️globals/🎨️.css` describes fullscreen navbar/footer behavior. Element story files provide visual examples.
