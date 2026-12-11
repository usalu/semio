# Signed Upload Retry After Disconnect

The actual signed actor upload caller and Store upload worker passed a new mocked-socket retry scenario: after one accepted byte and loss of its exact socket, the guest receives failure; a new socket gets a distinct actor owner and Hub request, ignores a stale receipt for the old request, begins at offset zero, and completes a replacement upload. No production defect was found in that sequence.

All six focused worker and caller cases passed in 20261210T230054793Z-48331-bj04ys. The receipt values are in the language-neutral retry-cases.json next to the test; SQLite independently checked the modeled transition outcomes in 20261210T230054749Z-48330-uvia09. This does not prove a real socket reconnect, Layout user retry, or Hub persistence.
