# Design cases that use values they do not ask for, 23 December

Read in the live tree; nothing built or changed. Search: `rustB-design-case-reads.mjs <norm>` (in this folder): every evaluator and the helpers it hands the case to, for reads the entry does not offer, fallback values and catch-all match arms. For each of the eight norms with `Entry` catalogues it found all entries and all evaluators, plus a planted case and a read planted into one real evaluator.

Direction means: what the hidden value does to the verdict compared with a plausible real value. It was judged by reading, not by calculation, and not against the printed standards. "Offered: yes" means the field exists but the case calculates when it is empty (rule 2 then asks to remove the fallback); "NO" means it must be added to `inputs` of the entry in the norm's catalogue (and to its input table).

## Counts

| Norm | Design cases with a favourable hidden value | With an unfavourable one | With a neutral or open one |
|---|---|---|---|
| EN 1990 | 8 | 10 | 11 |
| EN 1991 | 14 | 3 | 26 |
| EN 1992 | 5 | 0 | 0 |
| EN 1993 | 0 | 0 | 1 (C93-31) |
| EN 1995 | 12 | 0 | 19 |
| EN 1997 | 32 | 17 | 18 |
| EN 1994, EN 1998, DIN 4108, EN 1999, DIN EN 16798, DIN V 18599, ISO 16757, VDI 3805 | 0 | 0 | 0 |

A case can appear in more than one column. Rows that name "most entries" or "and others" are not counted in full.

## Favourable first

| Norm | Design cases | Input | Hidden value | Offered | Said on screen |
|---|---|---|---|---|---|
| EN 1990 | E90.21 | gamma_mf, gamma_ff | 1.0 (fatigue partial factors fixed at the most lenient) | yes | no |
| EN 1990 | E90.20 | gamma_sd, gamma_rd, eta, section | 1.0; the verification row stays met (only gamma_f and f_rep are guarded) | yes | no |
| EN 1990 | E90.10 | eta, material, gamma_m | eta 1.0; material "other"; value of gM.other not checked | yes | no |
| EN 1990 | E90.13, E90.30 | eta_d, gamma_m | 1.0 | yes | no |
| EN 1990 | E90.24 | w2 (cantilever, w_c default on the safe side) | 0: deflection part left out; w1 and w3 are guarded, w2 is not | yes | no |
| EN 1990 | E90.25 | altitude | 0 m in the psi values (information rows) | NO | no |
| EN 1990 | E90.09 | altitude | 0 m in the psi values (information rows) | yes | no |
| EN 1991 | E13.02, E13.09 | north_german_lowland | no: the exceptional snow load is left out | yes | no |
| EN 1991 | E14.02 | coast | inland profile | yes | no |
| EN 1991 | E14.04, E14.05 | c_o | 1.0 (no orography) | yes | no |
| EN 1991 | E13.01 | c_e | 1.0 (too low for a sheltered roof) | yes | no |
| EN 1991 | E14.08 | area, h_over_d, hp_over_h, pitch | 10 m2 (c_pe,10) and a flat squat building | yes | no |
| EN 1991 | E2.14, E2.15 | alpha (rail load classification) | 1.0 | yes | no |
| EN 1991 | E3.01, E3.02 | v_h (hoisting speed) | 0: smallest dynamic factor | yes | no |
| EN 1991 | E11.02 | finish | 0 kN: self weight without finishes | yes | no |
| EN 1991 | E15.06 | margin_k | 0 K | yes | no |
| EN 1991 | E15.01 | length | 100 m (too small for longer decks) | yes | no |
| EN 1992 | FA-04, FA-05, FA-08, FA-09 | gamma_inst | 1.0 of the NDP table: installation factor fixed to the best class | NO | yes, stays unverified |
| EN 1992 | FA-05 | type | cast-in anchor | NO | yes, stays unverified |
| EN 1992 | FA-05, FA-08 | e_nx, e_ny, x_min, x_max, y_min, y_max | centric load, no edges | NO | yes, stays unverified |
| EN 1992 | BR-08 | bracing | braced member | NO | yes, stays unverified |
| EN 1995 | T-11 | volume | k_vol = 1.0 | NO | no (silent) |
| EN 1995 | T-13 | a_left, a_right | unbounded: the bearing length is extended on both sides | NO | yes |
| EN 1995 | T-76 | f_tens_k, f_head_k, d_head | no tensile limit; 8 N/mm2; 2d | NO | yes |
| EN 1995 | T-101, T-102, T-106 | h_p | 20 mm protective panel | NO | yes |
| EN 1995 | T-61 | limit_fin_divisor | L/150, the most lenient limit | NO | yes |
| EN 1995 | T-80 | t_a1, t_a2 | 3 h_e and 5 h_e: thickness factor 1.0 | NO | yes |
| EN 1995 | T-10 | area_net | gross area (no holes) | NO | yes |
| EN 1995 | T-23 | load_case, load_pos | uniform load at the centroid (shortest lateral-torsional length from l) | NO | yes |
| EN 1995 | T-05 | length | 3000 mm size factor | NO | yes |
| EN 1995 | T-105 | kind1 | gypsum type F; any unlisted kind also counts as F, the most favourable class | yes | yes |
| EN 1997 | G-01, RW-05, RW-12 | z_w | no groundwater (RW-05: at the wall base) | yes | no |
| EN 1997 | SLOPE-01, 01B, 02, 05, 06 | gwl_level, ru, water_table | no water table, no pore pressure | yes | no |
| EN 1997 | SLOPE-03 | seepage | none | yes | no |
| EN 1997 | SLOPE-01..06, RW-01, RW-03, RW-04, RW-05, RW-07, RW-11, RW-12, EMB-01, ANC-03 | q (surcharge) | 0 | yes | no |
| EN 1997 | GEO-F01..F03 | hb_d, hl_d, mb_d, ml_d | 0: no horizontal load, no moment | yes | no |
| EN 1997 | GEO-F04 | h_q | 0 | yes | no |
| EN 1997 | EQU-01 | m_dst_q | 0 | yes | no |
| EN 1997 | PILE-06 | v, mx, my | 0 | yes | no |
| EN 1997 | PILE-04 | e | 0 | yes | no |
| EN 1997 | PILE-05 | beta (shaft factor) | 0.25 | yes | no |
| EN 1997 | UPL-01 | g_dst, q_dst | 0 | yes | no |
| EN 1997 | RW-01, RW-02, RW-04, RW-08 | beta_deg (ground slope) | 0 | yes | no |
| EN 1997 | RW-03 | mobilisation | 1.0: full passive pressure | yes | no |
| EN 1997 | RW-04 | ocr | 1.0: normally consolidated | yes | no |
| EN 1997 | RW-08 | kv | 0 | yes | no |
| EN 1997 | RW-11 | delta_deg, phi_base_deg | 2/3 phi wall friction; base friction equal to the backfill | yes | no |
| EN 1997 | EMB-01 | phi_deg | 30 degrees | yes | no |
| EN 1997 | GI-01 | gk (geotechnical category) | 2 | yes | no |
| EN 1997 | G-02, GI-13 | mode | mean value, not the cautious one | yes | no |
| EN 1997 | ANC-01 | xi_a | the smallest correlation factor | yes | no |

## Unfavourable

| Norm | Design cases | Input | Hidden value | Offered | Said on screen |
|---|---|---|---|---|---|
| EN 1990 | E90.13, E90.30 | v_known, dist | V unknown; normal distribution | yes | no |
| EN 1990 | E90.15 | t_d | 0 | yes | no |
| EN 1990 | E90.24 | cantilever, w_c | 0 | yes | no |
| EN 1990 | E90.27 | crowd, track | no crowd, ballasted: the lower limits | yes | no |
| EN 1990 | E90.15-E90.19, E90.26 | lead_psi | psi1 | NO (E90.17 offers it) | no |
| EN 1991 | E11.08, E2.06 | cover, slab_thickness, pavement | 0: no load spread | yes | no |
| EN 1991 | E12.04 | alpha_h | 0 | yes | no |
| EN 1997 | most ANC, EMB, GEO-F, PILE, RW, SLOPE, HYD, EQU, UPL entries | approach, situation | DA2, BS-P (largest factors); not offered in RW-01, RW-02, PILE-04, PILE-06: fixed safety class | mostly | no |
| EN 1997 | RW-01..04, RW-07, RW-08, RW-11, RW-12, GEO-F01..F03, GEO-F04, GI-02, SLS-01, SLS-02, EQU-01, UPL-01 | c, delta angles, d, gamma1, include_depth, e_p_k, u2, rigid_factor, sigma_p, m_tension, r_d | 0 or the cautious end | yes | no |

## Neutral/open

| Norm | Design cases | Input | Hidden value | Offered | Said on screen |
|---|---|---|---|---|---|
| EN 1990 | E90.15-E90.18, E90.26 | rc | 2 (K_FI 1.0); lower than needed for RC3, so favourable there | yes | no |
| EN 1990 | E90.26 | altitude | combination stays open for snow and cannot be completed | NO | open |
| EN 1990 | E90.02, E90.16, E90.23, E90.28, E90.29 | rc, gamma_f, set, category, structure, t_years, beta_t | class from CC or value of the standard | yes | no |
| EN 1990 | E90.24, E90.27 | ratio_*, f_min, *_limit, deflection_ratio | limit of the national annex (acc_v_limit, acc_h_limit not offered) | yes | no |
| EN 1991 | E12.02, E12.05-E12.07, E13.03, E13.09, E14.01, E14.05, E14.09-E14.16, E15.01, E15.08, E16.01-E16.03, E17.08, E2.03, E3.02, E4.04, E4.06 | rho, c_dir, c_season, c_s, c_d, c_pi (+0.2 and -0.3 are both evaluated), st, t_0_c, q_ca, k, axle, a, b, z, alpha_2, z_prime, v_b | recommended values of the standard or a derived value; not checked one by one against the printed text | yes | no |
| EN 1992 | 74 entries in all | see the script output; fyk, fpk, es, ep, eps_uk, k, situation and others | values of the standard or the whitelist of safe-side fallbacks ("situation" persistent is silent and cautious) | NO | whitelisted ones silent |
| EN 1993 | C93-31 | weld85_shear, weld85_shear_frequent | required but not offered: that branch cannot be completed | NO | open |
| EN 1995 | T-20..T-24, T-71..T-73 and others | area, i_y, i_z, w_y, w_z, gamma_m, material, material_gamma, kmod | optional overrides: the value follows from b, h, class, sc and duration; an entry can only make it worse | NO | yes |
| EN 1995 | T-70..T-73, T-91..T-97, T-103, T-104, T-122 and others | panel, wood, d_root, n_ef, shear_planes, kmod_2, rho_k, k_flux, kappa, eta, k_d, k_n, k_op, k_q | derived value or value of the standard | NO | mostly |
| EN 1997 | ANC-03, ANC-04, DEW-01, DEW-02, GI-03, GI-05, GI-06, GI-17, HYD-03, PILE-01..03, PILE-09, PILE-10, RW-09, RW-10, SLS-01B, SLS-02 | eta_kranz, gamma_s, tendon, aquifer, radius, r_well, nkt, alpha_e, er, cb, cs, cr, kind, k, cells, gamma_w, stiff, empirical, g_pile, s_ref_*, nu, shape, cs | assumed values whose direction depends on the site; worth a required input each | yes | no |

## Where the inputs belong

| Norm | Catalogue with the `inputs` lists, under the norm's `🧬️schema` |
|---|---|
| EN 1990, 1991, 1997, 1993, 1994 | `💡️inferences/⚖️checks/📇️catalogue` (and its sub-folders), table `📚️inputs` |
| EN 1992 | `💡️inferences/⚖️checks` (entry_of in the domain folders), table `🗄️registry/📚️inputs` |
| EN 1995 | `⚖️kernel` (`Entry` in the domain folders), table `case_inputs` |
| EN 1998 | `📐️formulas/📇️catalogue` |

## Norms without a real case found

| Norm | What was checked |
|---|---|
| EN 1994 (18 entries) | no fallback, no unoffered read. One fixed gamma_s = 1.15 (persistent, cautious) in `checks/🧮️catalogue`; not traced to an entry |
| EN 1998 (66 entries) | only empty-text fallbacks on source fields; all 19 catch-all arms end open, unverified or with no row |
| EN 1993 (36 entries) | only empty-text fallbacks; detail codes of the fatigue entries are followed by an error arm where read (attachment, plain and fastened details, continuous flange), the others were not all read |
| DIN 4108 | text search instead of the script (other shape): missing numbers become NaN, missing texts ""; no numeric fallback found. Whether an empty text takes a favourable branch was not checked case by case |
| EN 1999, DIN EN 16798, DIN V 18599, ISO 16757, VDI 3805 | no design-case catalogue: no input table, no `InputSpec` |

## Limits

- Helpers are followed by name, so a list can contain a read from a branch that an entry never reaches. Check the site before changing it.
- Out-of-range values: only catch-all match arms were searched, not if/else class ladders. For EN 1995 T-71, T-76 and T-77 the catch-all arms were not judged.
- Fixed safety factors: found through fallbacks and unoffered keys; a literal inside a formula is not found by this search.
- EN 1992 and EN 1995 print most fallbacks in the result text (EN 1992 also leaves the result unverified); EN 1990, 1991 and 1997 say nothing.
