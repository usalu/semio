# Planar CAD scene exports

The playground can export its current evaluated playhead as DXF or genuine DWG in model metres. The scene uses the same placement, route phase, style, mirroring, projected plan rotation, and scale representation as the drawing; structural views include structural arrows and moment diagrams. Thermal colour fields are explicitly refused because the CAD model cannot represent them. Encoding runs in a cancellable worker.

Four focused tests passed, including authored figure playhead changes, model-space transforms independently cross-checked with Three.js, unit metadata, DWG header and cancellation. The generated real DXF was independently audited by ezdxf with no errors or fixes and nine polylines. ezdwg opened the corresponding AC1024 DWG in metres and reported nine polylines. Generated audit files were removed. The project TypeScript check reported no errors in the new files, with unrelated existing framework errors remaining.
