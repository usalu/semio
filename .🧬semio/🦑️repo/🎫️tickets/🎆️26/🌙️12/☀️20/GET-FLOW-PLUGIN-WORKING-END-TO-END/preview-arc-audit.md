# Flow preview audit

The preview item walker recognizes native geometry handles, inline points, vectors, planes and meshes, plus drawings. It walks nested arrays and keyed lists. Mixed drawing/geometry payloads convert drawing paths to wire meshes; standalone drawing payloads preserve canvas layers. Drawing text has no wire outline in the mixed 3D payload, and mixed drawings use wire outlines rather than fills or stroke styling. The drawing clip path code deliberately hides clips containing arcs. These are remaining rich-preview limitations; reachability in the shipping host was not independently verified.

The mixed payload previously rendered SVG elliptical arc segments as chords. Arc segments now sample the SVG endpoint-to-center curve, respecting rotation, sweep, radius correction and large-arc choice. The shared arc fixture is checked by Rust and independently by Three.js SVGLoader.

Validation: repo test-file was requested for both tests but timed out after 300 seconds while waiting for machine capacity; blocker g1-m22-146 was reported.
