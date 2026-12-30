# Centre time

Centre time describes where the impulse-response energy sits in time. It is the energy-weighted mean time after the direct arrival, starting at zero for the direct path. [I-Simpa room acoustics documentation](https://i-simpa-wiki.readthedocs.io/fr/latest/room_acoustics_parameters.html#centre-time-t-s)

For this model, add the first moments of the discrete paths and the six diffuse tails. A tail with integrated energy E, start delay s relative to direct sound, and rate k = ln(10⁶) / RT60 contributes E × (s + 1/k) to the numerator and E to the denominator. The octave calculation uses one band. The broadband calculation combines the band energies before dividing their total moment by total energy.

The method returns seconds. An absorbing room with only the direct path gives zero. A participating lossless band or a zero-energy response gives an unavailable result. The estimate describes the simulated room response.

The browser calculation passed independent numerical quadrature over the tail and exact direct-only and lossless cases. The native engine passed its independent first-moment test. Five shared room cases passed cross-language parity for all broadband and octave centre times.
