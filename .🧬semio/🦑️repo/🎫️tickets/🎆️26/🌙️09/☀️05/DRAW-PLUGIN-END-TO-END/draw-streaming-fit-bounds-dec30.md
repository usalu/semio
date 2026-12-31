# Draw streaming fit bounds

Canvas fit now folds authored points, transformed path controls and image corners directly into one rectangle. Before the change the code copied authored point arrays, built temporary transformed tuples and allocated a new rectangle for each finite point. Zoom to Fit, Zoom to Selection and the navigator keep the same bounds rules. The pure bounds module is also listed in the required release Vite source witness.

Five focused tests passed in `20261230T153837072Z-97686-ny3i5g`. The neutral fixtures cover a 65,536-point path, nonfinite points, transformed images and hidden layers. Three.js independently computes the geometric expected values. Both release provenance tests passed in `20261230T153837038Z-97685-z5a42o`.

The integrated navigation suite could not import the current shared React renderer in `20261230T153702711Z-78181-w2l81s`: its analytic section module imports `sectionCylinder` from a file which currently exports `cylindricalCap`. That shared dependency issue is under separate active review. The queued native and frontend producers remain incomplete, so no fresh browser or Pages result is claimed.
