# Anchor Joint Remedy Verification

The interaction check uses the greater of concrete and steel utilization. The concrete tension resistance is the minimum of cone, pullout and splitting resistance. The shear resistance is the minimum of edge and pryout resistance. Requiring each changed field to decrease the initial maximum discards effective simultaneous changes when another mode remains governing. The joint search accepts a combined candidate within the numerical limit with Pass, Warning or UnverifiedBasis status. UnverifiedBasis tracks an unverified NDP.

The independent closed-form fixture in `anchor-joint-verification.py` uses the failure snapshot's anchor loads and dimensions. It checks that raising any single field eightfold still fails, while 250 mm embedment, 500 mm edge distance and 421.5 mm² steel area pass with utilization 0.4648. The initial pullout resistance is 124.69 kN and tension demand is 63.35 kN. The candidate is within the bounded joint scale scheme (the edge and steel values use scale five). The Shapely catalogue used the provisioned workspace Python environment and matched all five closed-form utilization values to a relative tolerance of `1e-10`.

Verification: `repo tools exec --light python -- <ticket>/anchor-joint-verification.py` passed. Cargo validation belongs to the coordinating agent.
