# 14: variable fillet with shared corners

Changed: edges sharing a vertex are blended with the constant radius min(r0, r1) over their whole length (not only at the vertex: unequal cone corners need non-iso spherical patches, too large here). Reported as `blend.variable-shared-corner`. Empty selection stays refused. A corner with 2 of 3 edges selected still refuses, as for constant fillets.

Files: blend job and refusal, law fixture.

Wiring and verdicts: as in 10.
