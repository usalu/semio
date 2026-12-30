# R154 preserves the camera direction when isolating a selection

Isolate selection frames the chosen entity through the existing viewport fit action, preserving camera direction. Show full model restores the pre-isolation orientation and framing. The standalone worker remains byte-identical to R153.

The R153 baseline switched Top to Orbit when entering isolation (`20261228T185413879Z-44155-qd622e`). Authenticated R154 Chromium retained Top, Front, and Right on entry and restored each overview after changing direction inside isolation. Earlier IFC4 also retained Top and measured 8.02326 m against the 8 m reference without a second camera setting. The IFC4.3 sample export matched the source byte for byte (`20261228T185626113Z-48709-v2hq3s`).

Authenticated and ordinary-source JSDOM checked the three axis directions and the existing tangent, stale plane, cancellation and near-tip cases (`20261228T185524432Z-46625-1qfyhl`, `20261228T185659259Z-49705-gtglnj`). Strict ordinary TypeScript `20261228T185659259Z-49704-nqq8tx` passed. Guarded source install `20261228T185644217Z-49269-fyrvh6`, ordinary comparison `20261228T185706931Z-49960-qxc11c`, Pages stage `20261228T185711599Z-50052-2dcoul` and independent installed check `20261228T185715614Z-50191-3qcet2` matched manifest `6d006901d82e7f371ff50039b7126a02cf4d59deb7b89d45aca4d4f3feef9992` and eight payloads totaling 6,384,523 bytes.
