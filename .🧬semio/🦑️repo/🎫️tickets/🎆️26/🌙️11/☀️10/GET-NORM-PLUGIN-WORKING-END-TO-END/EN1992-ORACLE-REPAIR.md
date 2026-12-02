# EN 1992 Oracle Repair

The schema compliance mirror used nominal depth, total steel and a formula approximation for minimum reinforcement. Minimum and maximum reinforcement parity now uses the independent catalogue oracle, which uses tension steel, effective depth, table tensile strength and the mean width of the tension zone. Its area-based width also handles irregular polygons; a triangular hand example checks both limits. The stud spacing drag parity uses the catalogue oracle because the mirror filters punching checks.

Both Python files compiled successfully. The catalogue self-check passed with the provisioned workspace site-packages, including the triangular section and the structuralcodes and concreteproperties comparisons. The integrated Rust suite remains to be run.

The remaining mirror compares characteristic steel/concrete stresses, quasi-permanent creep and stud layout. The column parity failure came from taking the absolute value of a negative uncracked steel tension result under compression; the oracle now clamps tensile and compressive stresses to zero before utilisation. A pure compression self-check passes.
