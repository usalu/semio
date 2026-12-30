"""🗣️ Draft of the EN 1998 refusal texts: per refusal the input keys, one English and one German sentence. Checks every old text and key against the sources and writes the table.

usage: python3 -I refusal-texts.py <✳️any folder> <out.json> <out.md>"""
import json, pathlib, re, sys
S, J, D = map(pathlib.Path, sys.argv[1:4])
C = S / "🧬️schema/📐️formulas/📇️catalogue"
E, R = "🧮️evaluators/🦀️.rs", "🧮️evaluators/🧱️retrofit/🦀️.rs"
SPEC = "a_g s_soil t_b t_c t_d t_1 mass v_rd"
ENERGY = "tw_welded_energy tw_bolted_energy tw_reinforced_energy tw_prestressed_energy tw_ceramic_energy tw_masonry_energy tw_liner_steel_energy tw_frp_energy tw_sway_energy tw_rocking_energy tw_vertical_energy"
WAVE = "*pipe_wave"
CIRC = "frp_splice_diameter frp_splice_bar_area frp_splice_strength frp_splice_perimeter frp_splice_count frp_splice_bar_diameter frp_splice_cover frp_splice_length frp_splice_existing frp_splice_modulus"
EFF = "effective_frp_basis effective_frp_source effective_frp_material effective_frp_width effective_frp_height effective_frp_radius effective_frp_thickness effective_frp_modulus effective_frp_strength effective_frp_concrete"
ROWS = [
(E,"Experimental damping must be between 0","xi_percent","Enter the measured damping between 0 and 100 percent.","Die gemessene Dämpfung zwischen 0 und 100 Prozent angeben."),
(E,"Select the damage limitation or design","tw_action","Select the seismic action: damage limitation or design.","Die Erdbebeneinwirkung wählen: Schadensbegrenzung oder Bemessung."),
(E,"Foundation component damping lies outside","tw_sway_xi tw_rocking_xi tw_vertical_xi","Enter a foundation damping within the range of EN 1998-6, Annex B.","Eine Gründungsdämpfung im Bereich von EN 1998-6, Anhang B, angeben."),
(E,"Supply positive total strain energy",ENERGY,"Enter strain energies that are not negative; at least one must be above zero.","Formänderungsenergien angeben, die nicht negativ sind; mindestens eine muss über null liegen."),
(E,"Select calculated or experimentally","tw_damping_source","Select where the modal damping comes from: calculated or measured.","Die Herkunft der modalen Dämpfung wählen: berechnet oder gemessen."),
(E,"Use positive spectrum and resistance",SPEC,"Enter positive values and corner periods in the order T_B ≤ T_C ≤ T_D.","Positive Werte und Eckperioden in der Reihenfolge T_B ≤ T_C ≤ T_D angeben."),
(E,"Include all cable and ice mass","guy_mass_model","Confirm that the mast model contains the full cable and ice mass and any impulsive cable response.","Bestätigen, dass das Mastmodell die gesamte Seil- und Eismasse und eine mögliche stoßartige Seilantwort enthält."),
(E,"Enter the positive mast height","guy_mast_height","Enter a mast height above zero.","Eine Masthöhe über null angeben."),
(E,"The sag model requires","guy_unit_weight","Enter the weight of cable and ice per volume, above zero.","Das Gewicht von Seil und Eis je Volumen angeben, größer als null."),
(E,"Model the equilibrium-dependent sag","guy_sag_model guy_mast_height","Select the model with cable sag for a mast of this height, or justify that the sag is negligible.","Für einen Mast dieser Höhe das Modell mit Seildurchhang wählen oder begründen, dass der Durchhang vernachlässigbar ist."),
(E,"Select the tested cable modulus","guy_modulus_basis","Select whether the modulus applies to the tested cable or to the strand.","Wählen, ob der Elastizitätsmodul für das geprüfte Seil oder für die Litze gilt."),
(E,"The preload must be positive","guy_preload_stress guy_seismic_stress","Enter a cable preload above zero and a seismic stress variation that is not negative.","Eine Seilvorspannung über null und eine seismische Spannungsänderung angeben, die nicht negativ ist."),
(E,"Use valid cable geometry","guy_length guy_area guy_inclination guy_modulus guy_wrap_angle guy_unit_weight guy_equilibrium_stress","Enter a valid cable geometry, a positive modulus and a tensile stress above zero.","Eine gültige Seilgeometrie, einen positiven Elastizitätsmodul und eine Zugspannung über null angeben."),
(E,"The behaviour factor must be","q_factor","Enter a behaviour factor of at least 1.","Einen Verhaltensbeiwert von mindestens 1 angeben."),
(E,"Confirm stable homogeneous ground","pipe_wave_basis","Confirm stable, uniform ground, a welded steel pipe and the wave model of EN 1998-4, Annex B.","Stabilen, gleichmäßigen Baugrund, ein geschweißtes Stahlrohr und das Wellenmodell nach EN 1998-4, Anhang B, bestätigen."),
(E,"Enter finite wave amplitudes",WAVE,"Enter wave speeds above zero and a valid pipe geometry and material.","Wellengeschwindigkeiten über null sowie gültige Rohrgeometrie und Werkstoffwerte angeben."),
(E,"Enter positive finite deck","spatial_deck_length spatial_length_limit","Enter a deck length and a limiting length above zero.","Eine Überbaulänge und eine Grenzlänge über null angeben."),
(E,"The ground type is uniform","spatial_ground_types spatial_deck_length spatial_length_limit","The ground is uniform and the deck is not longer than the limiting length, so this check is not needed.","Der Baugrund ist einheitlich und der Überbau nicht länger als die Grenzlänge, deshalb ist dieser Nachweis nicht nötig."),
(E,"Enter a nonnegative design displacement","spatial_ground_displacement spatial_reference_distance spatial_decorrelation","Enter a ground displacement and a reference distance that are not negative and a decorrelation distance above zero.","Eine Bodenverschiebung und einen Bezugsabstand, die nicht negativ sind, sowie einen Dekorrelationsabstand über null angeben."),
(E,"Enter the actual adjacent support","spatial_left_spacing spatial_right_spacing spatial_governing_strain spatial_opposite_factor","Enter the distances to the adjacent supports, and a strain and a factor β_r that are not negative.","Die Abstände zu den Nachbarstützen sowie eine Dehnung und einen Faktor β_r angeben, die nicht negativ sind."),
(E,"Select the effect quantity","*spatial","Select the kind of effect and use the same unit for all three values.","Die Art der Schnittgröße wählen und für alle drei Werte dieselbe Einheit verwenden."),
(E,"Enter finite structural effects","*spatial","Enter the three effects as numbers in the same unit.","Die drei Schnittgrößen als Zahlen in derselben Einheit angeben."),
(R,"Zusammengesetzten Querschnitt","retrofit_basis","Confirm the composite section and the materials according to EN 1998-3, A.4.2.2.","Den zusammengesetzten Querschnitt und die Werkstoffe nach EN 1998-3, A.4.2.2, bestätigen."),
(R,"Enter positive monolithic","retrofit_shear retrofit_moment retrofit_yield_rotation retrofit_ultimate_rotation","Enter resistances above zero and an ultimate rotation that is not smaller than the yield rotation.","Widerstände über null und eine Grenzrotation angeben, die nicht kleiner als die Fließrotation ist."),
(R,"Elastisches Verhalten","retrofit_basis","Confirm that the steel jacket stays elastic according to EN 1998-3, A.4.3.2.","Bestätigen, dass der Stahlmantel nach EN 1998-3, A.4.3.2, elastisch bleibt."),
(R,"Enter valid dimensions, angles","jacket_depth jacket_thickness jacket_width_ratio jacket_strut_angle jacket_strap_angle jacket_design_strength","Enter valid dimensions, angles and a design steel strength above zero for the jacket.","Gültige Abmessungen und Winkel sowie eine Bemessungsfestigkeit des Mantelstahls über null angeben."),
(R,"Stoßlage und Schraubenanordnung","jacket_splice_location","Select where the lap splice is and confirm the bolt layout.","Die Lage des Übergreifungsstoßes wählen und die Schraubenanordnung bestätigen."),
(R,"Enter positive lengths and nonnegative","jacket_splice_length jacket_length jacket_bolts_near jacket_bolts_far","Enter lengths above zero and whole numbers of bolt rows for each face.","Längen über null und ganze Zahlen von Schraubenreihen je Seite angeben."),
(R,"FRP-Detail und anwendbare","frp_basis","Confirm the detail of the fibre reinforcement and the shear resistances of the concrete.","Das Detail der Faserverbundverstärkung und die Schubwiderstände des Betons bestätigen."),
(R,"Enter positive circular diameter","frp_diameter frp_thickness frp_modulus","Enter a diameter, a thickness and a modulus above zero.","Durchmesser, Dicke und Elastizitätsmodul über null angeben."),
(R,"Select the FRP configuration","frp_configuration","Select how the fibre reinforcement surrounds the member.","Wählen, wie die Faserverbundverstärkung das Bauteil umschließt."),
(R,"Select strips or","frp_layout","Select strips or a continuous sheet.","Streifen oder durchgehendes Gelege wählen."),
(R,"Enter valid FRP dimensions","frp_depth frp_thickness frp_strut_angle frp_fibre_angle frp_modulus frp_concrete_tensile frp_debonding_factor frp_radius frp_web_width frp_ultimate frp_strip_width frp_strip_spacing frp_web_height","Enter valid dimensions, angles, bond values and material values of the fibre reinforcement.","Gültige Abmessungen, Winkel, Verbundwerte und Werkstoffwerte der Faserverbundverstärkung angeben."),
(R,"The circular-section branch","frp_member frp_configuration","Select a column as the member, or another configuration: the circular section applies to columns only.","Als Bauteil eine Stütze oder eine andere Anordnung wählen: der Kreisquerschnitt gilt nur für Stützen."),
(R,"Enter the positive shear span","frp_shear_span","Enter a shear span ratio of the column above zero.","Eine Schubschlankheit der Stütze über null angeben."),
(R,"Identify the concrete member","frp_member","Select the member type: beam, column or wall.","Die Bauteilart wählen: Balken, Stütze oder Wand."),
(R,"Enter finite shear demand","frp_existing frp_demand frp_web_cap frp_cyclic_cap","Enter a shear force and a resistance that are not negative and limits of web crushing above zero.","Eine Querkraft und einen Widerstand, die nicht negativ sind, sowie Grenzwerte des Stegdruckbruchs über null angeben."),
(R,"Umschnürung und Dehnungsansatz","conf_basis","Confirm the full wrap and the strain used.","Die vollständige Umschnürung und die angesetzte Dehnung bestätigen."),
(R,"Select a circular or rounded","conf_section","Select a circular or a rounded rectangular section.","Einen kreisförmigen oder einen rechteckigen Querschnitt mit gerundeten Ecken wählen."),
(R,"Enter valid section dimensions","conf_diameter conf_width conf_height conf_radius conf_thickness conf_modulus conf_strain conf_ultimate conf_gap","Enter valid section dimensions, material values, a valid strain and a valid clear gap between the strips.","Gültige Querschnittsabmessungen, Werkstoffwerte, Dehnung und einen gültigen lichten Streifenabstand angeben."),
(R,"Plastisches Gelenk und","cyclic_frp_basis","Confirm the plastic hinge and that it is fully wrapped.","Das plastische Gelenk und seine vollständige Umschnürung bestätigen."),
(R,"Enter positive geometry, FRP strength","cyclic_frp_width cyclic_frp_height cyclic_frp_depth cyclic_frp_length cyclic_frp_thickness cyclic_frp_ultimate cyclic_frp_factor","Enter values above zero; the wrap must be at least as long as the member is deep.","Werte über null angeben; die Umschnürung muss mindestens so lang sein, wie das Bauteil hoch ist."),
(R,"Document the assessment, member","frp_assessment_id frp_member_ref frp_source","This entry of the retrofit is missing: {label}","Diese Angabe zur Ertüchtigung fehlt: {label}"),
(R,"Krümmungsduktilitäten und","conf_demand_basis","Confirm the curvature ductilities and the material values.","Die Krümmungsduktilitäten und die Werkstoffwerte bestätigen."),
(R,"Enter positive ductilities","conf_target_ductility conf_available_ductility conf_concrete_mean conf_confidence conf_concrete_strain conf_jacket_strain conf_fibre_strain","Enter values above zero; the strain used for the jacket must be below the ultimate strain of the fibres.","Werte über null angeben; die angesetzte Dehnung der Umschnürung muss unter der Bruchdehnung der Fasern liegen."),
(R,"Kreisstütze und Bemessungsgrundlagen","frp_splice_basis","Confirm the circular column and the basis of the design values.","Die Kreisstütze und die Grundlage der Bemessungswerte bestätigen."),
(R,"Enter valid circular-column",CIRC,"Enter valid values; the required clamping pressure must be above the existing one.","Gültige Werte angeben; der erforderliche Klemmdruck muss über dem vorhandenen liegen."),
(R,"Geometrie und Werkstoffe des","rect_splice_basis","Confirm the geometry and the materials of the splice in the rounded rectangular section.","Die Geometrie und die Werkstoffe des Stoßes im gerundeten Rechteckquerschnitt bestätigen."),
(R,"Geometrie, Werkstoffe und vorhandenen",CIRC.replace("frp_splice_diameter","rect_splice_width rect_splice_height rect_splice_radius"),"Enter valid values; the required clamping pressure must be above the existing one.","Gültige Werte angeben; der erforderliche Klemmdruck muss über dem vorhandenen liegen."),
(R,"Der Klemmdruck liegt","frp_splice_strength frp_splice_bar_area frp_splice_length","The clamping pressure is too large to be calculated; check these values.","Der Klemmdruck ist zu groß für die Berechnung; diese Werte prüfen."),
(R,"Umschnürung, Geometrie und Werkstoffnachweis",EFF,"Confirm the wrap, name its source and enter valid dimensions and material values.","Die Umschnürung bestätigen, ihre Quelle nennen und gültige Abmessungen und Werkstoffwerte angeben."),
(R,"Die wirksame Spannung","effective_frp_modulus effective_frp_strength effective_frp_thickness","The effective stress is too large to be calculated; check these values.","Die wirksame Spannung ist zu groß für die Berechnung; diese Werte prüfen."),
(R,"Confirm the end-lap basis","lap_rotation_basis lap_rotation_source","Confirm the basis of the end lap and enter its source.","Die Grundlage des Endstoßes bestätigen und ihre Quelle angeben."),
(R,"Check positive inputs, whole","lap_rotation_length lap_rotation_wrap lap_rotation_bar lap_rotation_yield lap_rotation_concrete lap_rotation_confinement lap_rotation_bars","Enter values above zero, a whole number of bars and a sufficient wrap length.","Werte über null, eine ganze Stabzahl und eine ausreichende Umschnürungslänge angeben."),
]
CODES = """tower.damping-range tower.action tower.foundation-damping tower.energies tower.damping-source tower.spectrum
guy.mass-model guy.mast-height guy.unit-weight guy.sag-model guy.modulus-basis guy.stresses guy.geometry guy.behaviour-factor
pipe-wave.basis pipe-wave.values spatial.lengths spatial.not-needed spatial.set-a spatial.set-b spatial.effect-kind spatial.effects
concrete-jacket.basis concrete-jacket.values steel-jacket.basis steel-jacket.values jacket-splice.location jacket-splice.values
frp-shear.basis frp-shear.circular frp-shear.configuration frp-shear.layout frp-shear.values frp-shear.circular-member frp-shear.span-ratio frp-shear.member frp-shear.forces
confinement.basis confinement.section confinement.values cyclic-frp.basis cyclic-frp.values assessment-frp.source confinement-demand.basis confinement-demand.values
frp-splice.basis frp-splice.values rectangular-splice.basis rectangular-splice.values rectangular-splice.too-large
effective-frp.values effective-frp.too-large end-lap.basis end-lap.values""".split()
NOT_APPLICABLE = {"spatial.not-needed"}
LOOPS = {"tower.foundation-damping", "assessment-frp.source"}
assert len(CODES) == len(set(CODES)) == len(ROWS)
vocabulary = set(re.findall(r'InputSpec::\w+\(\s*"(\w+)"', (C / "📚️inputs/🦀️.rs").read_text(encoding="utf8")))
text = {f: (C / f).read_text(encoding="utf8") for f in (E, R)}
out, faults = [], []
catalogue = (C / "🦀️.rs").read_text(encoding="utf8")
entries = {}
for m in re.finditer(r'Entry \{ id: "([^"]+)".*?inputs: &\[(.*?)\], eval: ([\w:]+)', catalogue, re.S):
    entries.setdefault(m[3].split("::")[-1], []).append((m[1], set(re.findall(r'"(\w+)"', m[2]))))
for (f, start, keys, en, de), code in zip(ROWS, CODES):
    hits = [m.start() for m in re.finditer(re.escape('"' + start), text[f])]
    if len(hits) != 1: faults.append(f"{start}: {len(hits)} places"); continue
    at = hits[0]; body = text[f][text[f].rfind("\npub fn ", 0, at) if text[f].rfind("\npub fn ", 0, at) > text[f].rfind("\nfn ", 0, at) else text[f].rfind("\nfn ", 0, at):]
    body = body[: body.find("\n}\n") + 2]; used = re.findall(r'q\.[nt]\(\s*"(\w+)"', body) + (re.findall(r'"(\w+)"', body) if "for key in" in body or "for (index, key)" in body else [])
    named = [k for k in dict.fromkeys(used) if k in vocabulary and k != "pipe_wave_basis"] if keys.startswith("*") else keys.split()
    faults += [f"{start}: {k} is no input" for k in named if k not in vocabulary] + [f"{start}: {k} is not read here" for k in named if k not in used and not (k.startswith(("effective_frp_", "lap_rotation_")) and f'q.t("{k}")' in text[f] or f'q.n("{k}")' in text[f] and k.startswith("effective_frp_"))]
    name = re.match(r"\n(?:pub )?fn (\w+)", text[f][max(text[f].rfind("\npub fn ", 0, at), text[f].rfind("\nfn ", 0, at)):])[1]
    callers = entries.get(name, []) + [e for other in re.findall(r"fn (\w+)\([^{]*\{(?:(?!\n\}).)*?\b%s\(q" % name, text[f], re.S) for e in entries.get(other, [])]
    if not callers: faults.append(f"{start}: no entry calls {name}")
    faults += [f"{start}: {entry} does not declare {k}" for entry, declared in callers for k in named if k not in declared]
    out.append({"file": f, "line": text[f][:at].count("\n") + 1, "old": text[f][at + 1 : text[f].index('"', at + 1)], "code": "en1998." + code, "keys": ["{key}"] if code in LOOPS else named, "en": en.rstrip("."), "de": de.rstrip(".")} | ({"kind": "notApplicable"} if code in NOT_APPLICABLE else {}))
print(len(out), "rows;", len(faults), "faults"); print("\n".join(faults))
J.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
D.write_text("# EN 1998: draft of the 54 refusal texts (2026-12-23)\n\nNot in the code yet: the rewrite waits for the shared shape. Data: `en1998-refusal-texts.json`; checked by `en1998-pause-tools/refusal-texts.py` (every old text found once, every key read by its evaluator).\n\n| File:line | Code | Input keys | English | German |\n|---|---|---|---|---|\n" + "".join(f"| {'retrofit' if r['file'] == R else 'evaluators'}:{r['line']} | `{r['code']}`{' (not applicable)' if 'kind' in r else ''} | {', '.join('`' + k + '`' for k in r['keys'])} | {r['en']} | {r['de']} |\n" for r in out), encoding="utf8")
