# Directed technique flights

The line and cross-court spike demonstrations share the catalog approach clip and aim it into different lanes. On the beach the hitting contact is 0.25 m behind the net, allowing the lower contact height to clear the tape. The quick and high outside sets finish at the intended hitter contact. The quick reaches the middle in 0.39 seconds. The high sets peak at 5.70 m and descend 0.5 m inside each discipline’s antenna.

| Demo | Court | First ground contact or hitter position (x, y, z), metres | Clearance under ball above 2.43 m tape |
|---|---|---|---|
| Line | Indoor | 5.963, 0.105, −3.394 | 0.269 m |
| Line | Beach | 5.810, 0.107, −3.394 | 0.051 m |
| Cross | Indoor | 4.980, 0.105, 2.186 | 0.235 m |
| Cross | Beach | 4.736, 0.107, 1.836 | 0.039 m |
| Quick | Indoor | −0.750, 3.250, 0.000 | Same side |
| High outside | Indoor | −0.750, 3.100, −4.000 | Same side |
| High outside | Beach | −0.750, 3.100, −3.500 | Same side |

The choreography Gherkin and Vitest cases failed on both original regressions and passed after the change. The existing all-technique contact-speed and timeline-validity test also passed. The independent Python check in `directed-flight-oracle.py` integrated each emitted launch with SciPy 1.18.0 DOP853 and the existing Python volleyball force model. Surface and net events give the exact crossing coordinates in the table. The set endpoints agreed with the emitted timeline within 3 mm.

The high-set catalog asks for an apex near the antenna. In the demo the ball reaches its apex en route and reaches the hitter near the antenna on descent, with the modeled launch speed and a playable contact height.
