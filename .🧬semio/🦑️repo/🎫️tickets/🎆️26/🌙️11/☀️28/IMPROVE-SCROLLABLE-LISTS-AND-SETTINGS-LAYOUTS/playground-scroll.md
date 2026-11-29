# Planar drawing scroll and fit

At print size, the section and floor plan scroll inside the stage. A scrollable stage can receive keyboard focus, and scrolling outlines its frame in a colour that follows the drawing surface. The shared pane uses the native gutter when available and provides a persistent draggable scrollbar on overlay hosts.

Fit considers the available width and height, including the ruler below the drawing. A placement turns about its own ground point so the surrounding drawing retains its fitted bounds.

The Chrome checks cover a desktop section at 1380 × 900 and a touch-emulated floor plan at 390 × 844. Both exercised wheel and keyboard scrolling, the persistent overlay scrollbar, the active frame outline, and fitting a 200 m drawing at 1:1. The phone check also turns a placed figure after fitting. The catalog regression checks vertical scrollbar dragging and frame emphasis on desktop, touch portrait, and landscape.

- [Planar drawing browser check](./playground-scroll.cjs)
- [Catalog scrollbar browser check](./scrollbars.cjs)
