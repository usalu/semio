# Draw effect preview pixel budget

The previous preview protected each bitmap dimension but could still allocate almost 67 million pixels to one effect surface. The viewport requiring only 5160 × 2904 CSS pixels triggered a 47,587,328-pixel bitmap in the neutral red case `20261230T055100048Z-96489-rvw8vx`.

The compositor now limits each preview surface to 16,777,216 pixels. It trims the extra prefetch margin before lowering the resolution of the visible preview. If the required field including the effect spread still exceeds the limit, it reduces both axes uniformly and preserves coverage. The scale reserves enough room for floor and ceiling at both edges. Export raster settings use a separate path. This limit applies to a single preview surface, while a scene can hold multiple cached effects.

The fixtures exercise high-density square and portrait views, negative origins, wide views that keep full resolution, blur padding, and reuse on an unchanged viewport. The compositor uses controlled Canvas contexts. This verifies pixel allocation and region coverage, with native-browser process memory and timing still to be measured on the production candidate.

The final effect compositor suite passed eight of eight in `20261230T055441500Z-90787-x7wecm`, including the padded blur case. The expanded effects and mounted-source viewport suite had passed fourteen cases in `20261230T055149002Z-85619-og3lgl`; a later rerun halted the viewport portion in import analysis because its shared React host port gained a missing model-cache sibling. This is tracked as `g1-m10-1086`.
