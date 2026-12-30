# WebKit wheel zoom investigation

Against the served packed core `edbddf0e81285d41cbae052e3880a3e1cdafe4e1ab81b9577676c258db98b6ea`, the native WebKit journey reproduced the same 0.008175 whole-canvas changed-pixel share. A capture listener observed one pixel-mode wheel event at (705, 534), deltaY -400, targeting a DIV; the capture-phase `defaultPrevented` value was false and does not establish what later handlers did. The model canvas bounds were (0, 29, 1008, 816).

The saved before and after canvas images visibly show the statue growing. As an independent PNG measurement, pixels with red below 230 in the fixed center ROI x=[300,650), y=[180,550) cover a 144×173 bounding box and 7,163 pixels before, and a 176×212 bounding box and 10,817 pixels after. This is roughly 22% growth in both dimensions and 51% growth in the thresholded area. This single sample/color-specific measurement establishes a visible zoom for this run; it is not yet a cross-theme, cross-browser object detector.

The current gate downsamples the whole canvas to 200×200, counts only pixels with summed RGB difference above 45, then demands more than 1% of the entire canvas. That measurement is sensitive to model screen occupancy, color and background and can fail a visible zoom. The threshold was not lowered. The opt-in `SEMIO_REMODEL_WHEEL_DIAGNOSTIC=1` journey captures the pair and event details for constructing and validating a portable directional-scale assertion.

## Directional fixture gate

The ticket journey now registers the before PNG to the after PNG over the central fixture region, testing center-based scales from 1.00 to 1.40. It requires a best scale from 1.08 through 1.36 and a registered mean squared RGB error below half the unchanged error. This measures direction and proportional shape correspondence without relying on a color threshold or requiring the model to occupy a fixed share of the whole canvas. The unchanged image is explicitly rejected. A synthetic PNG case also rejects a zoom-out; PNG encoding and decoding use the independent pngjs implementation. This is intentionally a test of the known finished fixture and centered camera, not a general image registration algorithm.

Fresh packed runs against the same served core passed both browsers with no console errors. WebKit fitted 1.22 (unchanged error 110.96, registered 2.83; old pixel share 0.008175). Chrome fitted 1.22 (unchanged error 2740.16, registered 84.28; old share 0.016475). The captured pairs and synthetic negative controls passed the focused PNG suite. No product source changed.
