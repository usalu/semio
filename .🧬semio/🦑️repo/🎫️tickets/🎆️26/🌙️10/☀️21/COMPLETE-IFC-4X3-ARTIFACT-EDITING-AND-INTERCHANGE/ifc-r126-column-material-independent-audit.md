# R126 column material duplication independent audit

Static inspection of the ticket overlay against the R125 proposed authority and UI; no tests or browser were run. No concrete release blocker was established.

The inspection exports a material assignment only when the existing section proof and cached material inspector reassignable proof succeed. The duplication scan permits that exact relation ID once, requires a separately supplied valid material GUID and clones the relation with the copied product and the proven existing material ID. The original relation and material remain untouched; only the new clone and the containment update are emitted. The new relation deliberately clears optional Name and Description.

The two new root GUIDs must have valid form, differ from each other, and differ from every simple IFCROOT GUID scanned. Complex roots are refused for column duplication. Entity IDs are allocated above the largest observed ID; each clone checks the maximum before incrementing, so extra cloned axes and the material relation cannot silently wrap even though the initial reservation is a lower bound. The existing captured-history, snapshot, selection and revision check occurs before and after staged preview inside the history inspection callback; the subsequent history publication rechecks revision and cancellation. The extra material proof receives the same control and existing cooperative inspection.

Recommended edge verification: maximum-ID exhaustion at the final material clone, duplicate/new GUID collisions, a changed source material or selection during preparation, preserved source relation and material bytes, and exact undo/redo. This review does not certify external concurrent mutation outside the captured graph and history contracts.
