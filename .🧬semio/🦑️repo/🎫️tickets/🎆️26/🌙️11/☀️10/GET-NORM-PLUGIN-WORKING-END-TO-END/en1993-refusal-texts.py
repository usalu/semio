import json,re,glob,os,subprocess
R='/Users/ueli/Documents/semio/'
C=R+'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📇️catalogue/'
T=R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/'
vocab={i['key']:i for i in json.load(open(C+'📚️inputs/🔣️.json'))['inputs']}
POS=("Enter a finite number greater than 0 for “{label}”","Für „{label}“ eine endliche Zahl größer als 0 eingeben")
NEG=("Enter a finite number of at least 0 for “{label}”","Für „{label}“ eine endliche Zahl von mindestens 0 eingeben")
CHO=("“{value}” is not an option of “{label}”; select one of the listed options","„{value}“ ist keine Auswahl für „{label}“; eine der angebotenen Möglichkeiten wählen")
e=[]
def a(text,code,keys,en,de,where=None,note=''):
    e.append(dict(text=text,where=where,code=code,keys=keys if isinstance(keys,list) else [keys],en=en,de=de,note=note))
def each(text,pos,neg,where=None): e.append(dict(text=text,where=where,code='input.finite-positive / input.finite-non-negative',keys=pos+neg,positive=pos,nonNegative=neg,en=POS[0]+' | '+NEG[0],de=POS[1]+' | '+NEG[1],note='one sentence per failing input, the first failing key is named'))
G=['fy','gamma_ff','gamma_mf']
a('missing input {key}','input.missing',['{key}'],'Enter a value for “{label}”','Für „{label}“ einen Wert eingeben',note='has a shared rule already; only the label is new')
a('Enter a finite positive value for {key}','input.finite-positive',['{key}'],*POS)
a('Enter a finite nonnegative value for {key}','input.finite-non-negative',['{key}'],*NEG)
for f,k in (('hot_spot_fatigue','hot_spot_detail'),('runway_junction_fatigue','runway_detail'),('closed_stringer_fatigue','closed_connection_detail')): a('unknown model {detail}','value.not-an-option',k,*CHO,where=f)
a('unknown model {method}','value.not-an-option','closed_cutout_method',*CHO)
a('unknown model {group}','value.not-an-option','closed_splice_group',*CHO)
a('unknown model {kind}','value.not-an-option','closed_weld_type',*CHO)
LN='called for the lattice joint (lattice_*) and the lattice node (node_*): the caller passes the keys'
for s in ('section','joint','member'): a('unknown model {%s}'%s,'value.not-an-option',['lattice_'+s,'node_'+s],*CHO,note=LN)
a('The selected table has no factor for a K-joint vertical','en1993.lattice.vertical',['lattice_member','node_member'],'A K joint has no vertical; select the chord or a diagonal, or a joint with a vertical','Ein K-Knoten hat keinen Pfosten; Gurt oder Diagonale wählen oder einen Knoten mit Pfosten',note=LN)
a('The joint geometry exceeds the bounds of Table {table}','en1993.lattice.bounds',['lattice_beta','lattice_gamma','lattice_tau','lattice_angle','node_beta','node_gamma','node_ti','node_t0','node_angle'],'“{label}” = {value} is outside the range {min} to {max} of Table {table}','„{label}“ = {value} liegt außerhalb des Bereichs {min} bis {max} von Tabelle {table}',note=LN+'; the wall ratio of the node comes from node_ti / node_t0; four conditions, name the first failing one')
a('heating rate outside 2 to 50 K/min','en1993.fire.heating-rate','restrained_rate','The heating rate must be between 2 and 50 K/min; the steel law of EN 1993-1-2 applies only there','Die Aufheizrate muss zwischen 2 und 50 K/min liegen; nur dort gilt das Stahlgesetz nach EN 1993-1-2')
BAR=lambda p:[p+k for k in ('length','area','spring','e20','fy20')]
a('invalid restrained bar input','en1993.fire.bar',['restrained_temperature']+BAR('restrained_'),'No result for the restrained bar: check “{label}”','Kein Ergebnis für den behinderten Stab: „{label}“ prüfen',note='solve returns only None; it must return the failing input before a key can be named')
a('invalid transient restrained bar input','en1993.fire.flux-bar',['flux_bar_net','flux_bar_section','flux_bar_duration']+BAR('flux_bar_'),'No temperature history for the restrained bar: check “{label}”','Kein Temperaturverlauf für den behinderten Stab: „{label}“ prüfen',note='as above')
a('Table B.1 applies to cracks starting at the weld toe','en1993.hot-spot.crack','hot_spot_crack','Table B.1 covers only cracks starting at the weld toe, not at the root','Tabelle B.1 gilt nur für Risse, die am Nahtübergang beginnen, nicht an der Wurzel')
a('Confirm the Table B.1 fabrication conditions and include misalignment in the structural stress','en1993.hot-spot.basis','hot_spot_basis','Confirm the fabrication conditions of Table B.1 and that the structural stress includes misalignment','Die Ausführungsbedingungen nach Tabelle B.1 bestätigen und dass die Strukturspannung den Versatz enthält')
a('Table B.1 requires a weld toe angle of at most 60 degrees for this detail','en1993.hot-spot.angle','hot_spot_angle','This detail of Table B.1 requires a weld toe angle of 0° to {limit}°','Dieses Detail nach Tabelle B.1 verlangt einen Nahtanstiegswinkel von 0° bis {limit}°',note='limit = registry row annex-b.toe-angle')
S='Enter finite stresses and positive partial factors and yield strength'
each(S,G,['hot_spot_range','hot_spot_frequent'],'hot_spot_fatigue'); each(S,G,['runway_range','runway_frequent'],'runway_junction_fatigue')
a('Confirm the Table 8.10 geometry and wheel-load stress basis, including EN 1993-1-8 conformity where effective full penetration is used','en1993.runway.basis','runway_basis','Confirm the geometry of Table 8.10 and the wheel-load stress; effective full penetration must also comply with EN 1993-1-8','Die Geometrie nach Tabelle 8.10 und die Radlastspannung bestätigen; wirksam durchgeschweißte Nähte müssen auch EN 1993-1-8 entsprechen')
a('Use the vertical compressive stress range in the web','en1993.runway.web','runway_location','This detail is assessed in the web: select the web and enter its vertical compressive stress range','Dieses Detail wird im Steg nachgewiesen: den Steg wählen und dessen vertikale Druckspannungsschwingbreite eingeben')
a('Use the vertical compressive stress range in the weld throat','en1993.runway.throat','runway_location','This detail is assessed in the weld throat: select the throat and enter its vertical compressive stress range','Dieses Detail wird im Nahtquerschnitt nachgewiesen: die Naht wählen und deren vertikale Druckspannungsschwingbreite eingeben')
a('Confirm the open stringer geometry and the direct stress basis for Table 8.9 detail 1','en1993.deck.open-end','deck_open_end_basis','Confirm the geometry of the open stringer and the direct stress for Table 8.9, detail 1','Die Geometrie der offenen Längsrippe und die Normalspannung für Tabelle 8.9, Detail 1 bestätigen')
each('Enter a positive plate thickness for Table 8.9 detail 1',['deck_open_thickness'],[])
a('Confirm the continuous open stringer and the cross-girder web stress basis for Table 8.9 detail 2','en1993.deck.open-cross','deck_open_cross_basis','Confirm that the open stringer is continuous and that the stresses are those in the cross-girder web, for Table 8.9, detail 2','Bestätigen, dass die offene Längsrippe durchläuft und die Spannungen im Steg des Querträgers gelten, für Tabelle 8.9, Detail 2')
each('Enter a positive damage equivalence and impact factor',['deck_cross_equivalence'],[])
each('Enter a positive cross-girder web thickness',['closed_web_thickness'],[])
each('Enter a positive rib splice thickness',['closed_splice_thickness'],[])
a('Confirm all applicable geometry, fabrication and stress requirements, including backing tack-weld placement for detail 4','en1993.closed.basis','closed_geometry','Confirm geometry, fabrication and stresses of this detail in Table 8.8; for detail 4 also the position of the tack welds of the backing strip','Geometrie, Ausführung und Spannungen dieses Details nach Tabelle 8.8 bestätigen; bei Detail 4 auch die Lage der Heftnähte der Schweißbadsicherung')
a('Confirm the rib and weld geometry and the bending stress basis','en1993.closed.weld-basis','closed_geometry','Confirm the geometry of rib and weld and that the moment gives the bending stress in the weld','Die Geometrie von Rippe und Naht bestätigen und dass das Moment die Biegespannung in der Naht ergibt')
each('Enter positive rib wall and weld throat thicknesses',['closed_weld_rib_thickness','closed_weld_throat'],[])
a('The weld fit-up dimensions exceed the limits in Table 8.8','en1993.closed.fit-up','closed_weld_gap','The root gap may be at most {limit} mm for Table 8.8, detail 8','Der Wurzelspalt darf für Tabelle 8.8, Detail 8 höchstens {limit} mm betragen',note='limit = registry row t88.8.gap; at this point only the gap can fail')
a('Confirm the in-plane pinned model, external member loads and Table 8.7 detail','en1993.lattice.basis','lattice_basis','Confirm the pinned model in the plane of the truss, the external member loads and a detail of Table 8.7','Das Gelenkmodell in der Fachwerkebene, die äußeren Stablasten und ein Detail nach Tabelle 8.7 bestätigen')
each('Enter a finite nonnegative stress range and positive category and partial factors',['delta_sigma_c','gamma_ff','gamma_mf'],['lattice_range'])
a('Document the single-angle geometry, applicable equivalent net area, material strength, partial factor and source. Einzelwinkelgeometrie, anwendbare gleichwertige Nettofläche, Materialfestigkeit, Teilsicherheitsbeiwert und Quelle dokumentieren.','en1993.angle.input',['angle_one_leg_basis','angle_one_leg_source','angle_one_leg_count','angle_one_leg_d0','angle_one_leg_fu','angle_one_leg_gamma','angle_one_leg_edge','angle_one_leg_thickness','angle_one_leg_pitch','angle_one_leg_net_area'],'No resistance for the angle connected by one leg: enter or confirm “{label}”','Keine Tragfähigkeit für den einschenklig angeschlossenen Winkel: „{label}“ eingeben oder bestätigen',note='angle_resistance returns only None; it must return the failing input. With one bolt edge and thickness count, with more pitch and net area')
each('Provide a finite nonnegative design tension. Endliche nichtnegative Bemessungszugkraft angeben.',[],['angle_one_leg_demand'])
a("Confirm the detail's material, execution and applicable gross, net, tensile or shank stress section",'en1993.t81.basis','detail81_basis','Confirm material, execution and the cross-section the stress refers to: gross, net, tensile stress area or shank','Werkstoff, Ausführung und den Bezugsquerschnitt der Spannung bestätigen: Brutto-, Netto-, Spannungs- oder Schaftquerschnitt')
a('The selected hole detail needs both edge and end distances of at least 1.5 times the bolt diameter','en1993.t81.edge',['detail81_end_parallel','detail81_edge_transverse'],'“{label}” must be at least {limit} times the diameter d','„{label}“ muss mindestens das {limit}-Fache des Durchmessers d betragen',note='limit = registry row t81.holes.edge; the loop knows the key')
a('Where adjacent holes are present, pitching in both directions must be at least 2.5 times the bolt diameter','en1993.t81.pitch',['detail81_pitch_parallel','detail81_pitch_transverse'],'“{label}” must be at least {limit} times the diameter d, or 0 without a neighbouring hole','„{label}“ muss mindestens das {limit}-Fache des Durchmessers d betragen, oder 0 ohne benachbartes Loch',note='limit = registry row t81.holes.pitch; the loop knows the key')
each('The nominal shear stress ranges must be finite and nonnegative',[],['detail81_range','detail81_frequent','detail81_shear_force','detail81_frequent_force'])
a('For Table 8.1 detail 15 the threads must be outside the shear plane','en1993.t81.threads','detail81_threads','Table 8.1, detail 15 applies only with the thread outside the shear plane','Tabelle 8.1, Detail 15 gilt nur, wenn das Gewinde außerhalb der Scherfuge liegt')
a('Detail 15 uses fitted bolts or normal class 5.6, 8.8 or 10.9 bolts without load reversal','en1993.t81.bolt',['detail81_bolt_type','detail81_reversal','detail81_bolt_grade'],'Table 8.1, detail 15 needs fitted bolts, or normal bolts of class 5.6, 8.8 or 10.9 without load reversal','Tabelle 8.1, Detail 15 verlangt Passschrauben oder normale Schrauben der Klasse 5.6, 8.8 oder 10.9 ohne Lastumkehr',note='three causes: name the reversal or the class when a normal bolt is selected')
a('Declare whether weathering steel is used for the unfastened detail','en1993.t81.steel','detail81_steel','Select ordinary or weathering steel; weathering steel has a lower category','Normalen oder wetterfesten Stahl wählen; wetterfester Stahl hat einen niedrigeren Kerbfall')
a('Detail 13 requires no load reversal for non-preloaded bolts in clearance holes','en1993.t81.reversal','detail81_reversal','Table 8.1, detail 13 applies only without load reversal: non-preloaded bolts in clearance holes','Tabelle 8.1, Detail 13 gilt nur ohne Lastumkehr: nicht vorgespannte Schrauben in Löchern mit Lochspiel')
for t,k,n in (('Select a detail listed in Table 8.1','detail81_detail','8.1'),('Select a longitudinal weld detail listed in Table 8.2','weld82_detail','8.2'),('Select a transverse butt weld listed in Table 8.3','weld83_detail','8.3'),('Select an attachment or stiffener listed in Table 8.4','weld84_detail','8.4'),('Select a construction detail listed in Table 8.5','weld85_detail','8.5'),('Select a construction detail listed in Table 8.6','hollow_detail','8.6')):
    a(t,'en1993.detail.select',k,'Select a construction detail of Table '+n,'Ein Konstruktionsdetail aus Tabelle '+n+' wählen')
a('Provide the method and applicable evidence for the crack consequence, maintenance programme and damage-tolerance basis. Nachweiskonzept und zutreffende Nachweise zu Rissfolgen, Instandhaltung und Schadenstoleranz erfassen.','en1993.fatigue-method.evidence',['fatigue_method','fatigue_rapid_failure','fatigue_lifetime_maintenance','fatigue_maintenance_record','fatigue_tolerance_basis'],'The choice of the fatigue method is not justified yet: enter “{label}”','Die Wahl des Ermüdungsnachweises ist noch nicht begründet: „{label}“ angeben',note='name the first one still unknown, in this order')
a('Confirm the selected detail geometry, fabrication, inspection and stress locations','en1993.t86.basis','hollow_execution','Confirm geometry, fabrication, inspection and stress location of the detail in Table 8.6','Geometrie, Ausführung, Prüfung und Spannungsstelle des Details nach Tabelle 8.6 bestätigen')
a('Table 8.6 is limited to positive wall thicknesses up to 12.5 mm','en1993.t86.wall','hollow_wall','Table 8.6 applies to wall thicknesses above 0 and up to {limit} mm','Tabelle 8.6 gilt für Wanddicken über 0 bis {limit} mm',note='limit = registry row t86.wall')
a('Detail 1 requires a circular tube diameter below 200 mm','en1993.t86.diameter','hollow_diameter','Table 8.6, detail 1 applies to tube diameters above 0 and below {limit} mm','Tabelle 8.6, Detail 1 gilt für Rohrdurchmesser über 0 und unter {limit} mm',note='limit = registry row t86.1.diameter')
a('Enter a valid slot detail angle','en1993.t86.slot-angle','hollow_slot_angle','Enter a slot angle of 0° to 180°','Einen Schlitzwinkel von 0° bis 180° eingeben')
a('The weld reinforcement is limited to 10% of the weld dimension for details 3 and 4','en1993.t86.reinforcement',['hollow_reinforcement','hollow_weld_dimension'],'For Table 8.6, details 3 and 4 the weld reinforcement may be at most {limit} % of the weld dimension','Für Tabelle 8.6, Details 3 und 4 darf die Nahtüberhöhung höchstens {limit} % der Nahtabmessung betragen',note='limit = 100 × registry row t86.reinforcement; a weld dimension of 0 or less takes input.finite-positive')
a('Detail 5 has an attachment width limit of 100 mm along the stress. Other details require Table 8.4','en1993.t86.attachment','hollow_attachment_width','Table 8.6, detail 5 applies to attachment widths above 0 and up to {limit} mm along the stress; use Table 8.4 for wider attachments','Tabelle 8.6, Detail 5 gilt für Anschlussbreiten über 0 bis {limit} mm in Spannungsrichtung; für breitere Anschlüsse Tabelle 8.4 verwenden',note='limit = registry row t86.5.width')
a('Load-carrying fillet-welded endplates in details 8 and 9 require wall thickness at most 8 mm','en1993.t86.endplate-wall','hollow_wall','Table 8.6, details 8 and 9 (end plates with fillet welds) apply to wall thicknesses up to {limit} mm','Tabelle 8.6, Details 8 und 9 (Kopfplatten mit Kehlnähten) gelten für Wanddicken bis {limit} mm',note='limit = registry row t86.wall-step')
S='Enter finite nonnegative stress ranges and positive material and partial-factor values'
each(S,G,['hollow_range','hollow_frequent'],'hollow_section_fatigue'); each(S,G,['node_equiv_range','node_frequent_range'],'lattice_node_fatigue')
each('Enter finite nonnegative weld throat shear stress ranges',[],['hollow_weld_shear','hollow_weld_frequent_shear'])
a('Declare whether the weld has start or stop positions','en1993.t82.stop','weld82_stop','Select whether the weld has start or stop positions','Wählen, ob die Naht Ansatzstellen hat')
a('Exactly 60 mm requires an approved category basis. The English Table 8.2 includes this boundary','en1993.t82.cope-limit','weld82_cope_basis','The language versions of Table 8.2 differ for a cope hole of exactly {limit} mm: select the approved rule','Für einen Freischnitt von genau {limit} mm weichen die Sprachfassungen von Tabelle 8.2 ab: die bestätigte Regel wählen',note='limit = registry row t82.9.cope. With the option din the same refusal comes again, so its text must then say that the DIN version gives no category here; wording to be checked in print')
a('For a cope hole over 60 mm, Table 8.4(1) requires the attachment thickness to be less than its height','en1993.t82.cope-attachment',['weld82_attachment_thickness','weld82_attachment_height'],'For a cope hole over {limit} mm the attachment must be thinner than it is high (Table 8.4, detail 1)','Bei einem Freischnitt über {limit} mm muss der Anschluss dünner als hoch sein (Tabelle 8.4, Detail 1)',note='limit = registry row t82.9.cope')
a('Select the repaired weld category or document specialist grinding, satisfactory verification and the original category','en1993.t82.repair','weld82_repair','Select the repaired weld, or the original category if grinding by a specialist and the inspection are documented','Die reparierte Naht wählen, oder den ursprünglichen Kerbfall, wenn Schleifen durch eine Fachkraft und Prüfung belegt sind')
a('Confirm the specified weld process, preparation, inspection and stress location','en1993.t82.basis','weld82_basis','Confirm welding process, preparation, inspection and stress location for Table 8.2','Schweißverfahren, Nahtvorbereitung, Prüfung und Spannungsstelle für Tabelle 8.2 bestätigen')
a('Details 1 and 2 exclude ordinary start or stop positions. Check detail 3 when applicable','en1993.t82.no-stops',['weld82_stop','weld82_detail'],'Table 8.2, details 1 and 2 exclude start or stop positions; for a weld with stops check detail 3','Tabelle 8.2, Details 1 und 2 schließen Ansatzstellen aus; für eine Naht mit Ansatzstellen Detail 3 prüfen')
a('Detail 3 represents a mechanized weld containing start or stop positions','en1993.t82.stops',['weld82_stop','weld82_detail'],'Table 8.2, detail 3 is a weld with start or stop positions; without them select detail 1 or 2','Tabelle 8.2, Detail 3 ist eine Naht mit Ansatzstellen; ohne Ansatzstellen Detail 1 oder 2 wählen')
a('Detail 8 requires the weld gap to web height ratio g/h to be at most 2.5','en1993.t82.gap',['weld82_gap','weld82_web_height'],'Table 8.2, detail 8 requires g/h of at most {limit}: gap between the weld segments to web height','Tabelle 8.2, Detail 8 verlangt g/h von höchstens {limit}: Lücke zwischen den Nahtabschnitten zu Steghöhe',note='limit = registry row t82.8.gap')
a('Declare the longitudinal butt weld finishing and inspection conditions','en1993.t82.finish','weld82_finish','Select how the longitudinal butt weld is finished and inspected','Wählen, wie die Längsstumpfnaht nachbehandelt und geprüft ist')
a('Assess the cover-plate ends under Table 8.5(6) or (7) and enter their governing utilization','en1993.t82.ends','weld82_ends','Check the cover-plate ends separately with Table 8.5, detail 6 or 7, and enter the governing utilisation','Die Gurtlamellenenden getrennt nach Tabelle 8.5, Detail 6 oder 7 nachweisen und die maßgebende Ausnutzung eingeben')
a('Confirm the selected detail, required weld finishing and applicable stress definition','en1993.t84.basis','weld84_basis','Confirm detail, weld finishing and stress definition for Table 8.4','Detail, Nahtnachbehandlung und Spannungsdefinition für Tabelle 8.4 bestätigen')
a('Detail 1 requires an attachment thinner than its height. Use Table 8.5 detail 5 or 6 where applicable','en1993.t84.thinner',['weld84_thickness','weld84_height'],'Table 8.4, detail 1 requires an attachment thinner than it is high; otherwise check Table 8.5, detail 5 or 6','Tabelle 8.4, Detail 1 verlangt einen Anschluss, der dünner als hoch ist; sonst Tabelle 8.5, Detail 5 oder 6 prüfen')
a('Detail 2 requires attachment length over 100 mm and angle below 45°','en1993.t84.sloped',['weld84_length','weld84_angle'],'Table 8.4, detail 2 requires a length over 100 mm and a transition angle from 0° to below {limit}°','Tabelle 8.4, Detail 2 verlangt eine Länge über 100 mm und einen Übergangswinkel von 0° bis unter {limit}°',note='limit = registry row t84.2.angle; the 100 mm are a literal in the code')
a('Detail 3 requires a radius over 150 mm and a full-penetration reinforced weld extending beyond that radius','en1993.t84.radius',['weld84_radius','weld84_reinforced_length'],'Table 8.4, detail 3 requires a radius over {limit} mm and a full-penetration reinforcement longer than the radius','Tabelle 8.4, Detail 3 verlangt einen Radius über {limit} mm und eine durchgeschweißte Verstärkungsnaht, die länger als der Radius ist',note='limit = registry row t84.3.radius')
a('The selected transverse attachment has tabulated categories only up to ℓ = 80 mm','en1993.t84.length','weld84_length','Table 8.4 has categories for transverse attachments only up to ℓ = 80 mm','Tabelle 8.4 enthält Kerbfälle für Queranschlüsse nur bis ℓ = 80 mm')
each('Enter finite nonnegative stress ranges at the specified section',[],['weld84_range','weld84_frequent'])
a('Confirm the Table 8.7 detail shape and weld construction','en1993.t87.basis','node_geometry','Confirm the shape and the weld execution of the detail in Table 8.7','Form und Schweißnahtausführung des Details nach Tabelle 8.7 bestätigen')
a('Select a member present in the chosen joint','en1993.t87.member',['node_member','node_joint'],'The selected joint has no such member; a vertical exists only in an N joint','Der gewählte Knoten hat diesen Stab nicht; einen Pfosten gibt es nur im N-Knoten')
a('Select a circular or rectangular hollow-section K or N joint','en1993.t87.joint',['node_section','node_joint'],'Select a K or N joint of circular or rectangular hollow sections','Einen K- oder N-Knoten aus Kreis- oder Rechteckhohlprofilen wählen')
a('The wall thicknesses, section dimensions, diagonal angle or eccentricities exceed the limits in Table 8.7','en1993.t87.limits',['node_ti','node_t0','node_chord_width','node_chord_height','node_brace_width','node_angle','node_eip','node_eop'],'“{label}” is outside the limits of Table 8.7: {rule}','„{label}“ liegt außerhalb der Grenzen von Tabelle 8.7: {rule}',note='ten conditions in one text; the site must be split so that rule and key are those of the first failing condition: 0 < t ≤ wall, t₀ ≥ tᵢ, b₀ ≤ width, b₀/tᵢ ≤ slenderness, bᵢ/b₀ within its range, angle range, −0.5 h₀ ≤ e ≤ 0.25 h₀, |e out of plane| ≤ factor × b₀')
a('Enter a positive gap within the limits of the joint detail in Table 8.7','en1993.t87.gap','node_gap','The gap g must be greater than 0; for rectangular sections also at least 2 t₀ and between 0.5 and 1.1 times (b₀ − bᵢ)','Der Spalt g muss größer als 0 sein; bei Rechteckprofilen auch mindestens 2 t₀ und zwischen dem 0,5- und 1,1-Fachen von (b₀ − bᵢ)')
a('Enter an overlap q/p between 30% and 100%','en1993.t87.overlap','node_overlap','Enter an overlap ratio q/p from {limit} to 1','Ein Überlappungsverhältnis q/p von {limit} bis 1 eingeben',note='limit = registry row t87.overlap-min; the field takes a ratio, not per cent')
a('Confirm the nominal stress basis and any pinned-model assumptions','en1993.t87.stress','node_stress_basis','Select how the stress was calculated: complete model or pinned model','Wählen, wie die Spannung berechnet wurde: vollständiges Modell oder Gelenkmodell')
a('The selected detail requires a taper slope no more than {maximum}','en1993.t83.taper','weld83_slope','This detail of Table 8.3 requires a taper slope of at most {maximum}','Dieses Detail nach Tabelle 8.3 verlangt eine Neigung von höchstens {maximum}')
a('Weld convexity exceeds the {}% limit for the selected detail','en1993.t83.convexity',['weld83_reinforcement','weld83_weld_width'],'The weld convexity may be at most {limit} % of the weld width for this detail','Die Nahtüberhöhung darf bei diesem Detail höchstens {limit} % der Nahtbreite betragen')
a('Detail 17 requires t₂ ≥ t₁','en1993.t83.thicker',['weld83_thicker','weld83_thickness'],'Table 8.3, detail 17: t₂ is the thicker plate and must not be less than t₁','Tabelle 8.3, Detail 17: t₂ ist das dickere Blech und darf nicht kleiner als t₁ sein')
a('Confirm the approved classification reference for detail 19. The English and German tables cite different detail 4 references','en1993.t83.reference','weld83_cross_reference','The language versions of Table 8.3 refer to different tables for detail 19: select the approved one','Die Sprachfassungen von Tabelle 8.3 verweisen für Detail 19 auf verschiedene Tabellen: die bestätigte wählen')
a('Select the weld transition detail for the continuous flange','en1993.t83.flange','weld83_flange','Select the transition of the continuous flange: as welded or rounded','Den Übergang am durchlaufenden Flansch wählen: wie geschweißt oder ausgerundet')
a('Confirm the selected geometry, preparation, welding and inspection conditions for the tabulated detail','en1993.t83.basis','weld83_basis','Confirm geometry, preparation, welding and inspection of the detail in Table 8.3','Geometrie, Nahtvorbereitung, Schweißen und Prüfung des Details nach Tabelle 8.3 bestätigen')
a('Declare whether the backing strip has a confirmed good fit','en1993.t83.fit','weld83_fit','Select whether a good fit of the backing strip is confirmed','Wählen, ob eine gute Passung der Schweißbadsicherung bestätigt ist')
a('Detail 16 requires uncertain fit or backing welds ending within 10 mm of the plate edge','en1993.t83.not-16',['weld83_detail','weld83_fit','weld83_end_distance'],'With a good fit and backing welds ending more than {limit} mm from the plate edge select detail 14 or 15, not 16','Bei guter Passung und Nahtenden mehr als {limit} mm vom Blechrand Detail 14 oder 15 wählen, nicht 16',note='limit = registry row t83.backing.distance')
a('With uncertain fit or a backing weld within 10 mm of the plate edge use detail 16','en1993.t83.use-16',['weld83_detail','weld83_fit','weld83_end_distance'],'With an uncertain fit or backing welds ending within {limit} mm of the plate edge select detail 16','Bei unsicherer Passung oder Nahtenden höchstens {limit} mm vom Blechrand Detail 16 wählen',note='limit = registry row t83.backing.distance')
TC='called for weld85_* and for detail 19 of Table 8.3 (weld83_*): the caller passes the keys'
each('Enter positive dimensions ℓ and t for the assessed plate',['weld85_length','weld85_plate','weld83_length','weld83_thickness'],[]); e[-1]['note']+='; '+TC
a('The published Table 8.5 detail 1 covers ℓ < 50 mm and 50 mm < ℓ ≤ 80 mm. Obtain a documented category for ℓ = 50 mm','en1993.t85.l50',['weld85_length','weld83_length'],'Table 8.5, detail 1 gives no category for exactly ℓ = 50 mm, only below and above; use a documented category','Tabelle 8.5, Detail 1 nennt für genau ℓ = 50 mm keinen Kerbfall, nur darunter und darüber; einen belegten Kerbfall verwenden',note=TC)
each('Enter positive cover-plate length and plate thicknesses',['weld85_length','weld85_plate','weld85_cover'],[])
a('Weld ends must be at least 10 mm from the plate end','en1993.t85.end','weld85_end_distance','The weld must end at least {limit} mm from the plate end','Die Naht muss mindestens {limit} mm vor dem Blechende enden',note='limit = registry row t85.4-9.end')
a('Load-carrying plate misalignment must be at most 15% of the intermediate plate thickness','en1993.t85.misalignment',['weld85_misalignment','weld85_intermediate'],'The misalignment of the loaded plates may be at most {limit} % of the intermediate plate thickness','Der Versatz der belasteten Bleche darf höchstens {limit} % der Dicke des Zwischenblechs betragen',note='limit = 100 × registry row t85.misalignment; an intermediate thickness of 0 or less takes input.finite-positive')
each('Enter finite nonnegative ranges for longitudinal weld throat shear',[],['weld85_shear','weld85_shear_frequent'])
each('Enter finite nonnegative ranges for the transverse weld throat stress',[],['weld85_root','weld85_root_frequent'])
a('Table 8.5(10) uses the EN 1994-2 headed-stud fatigue procedure, with category 90 MPa and m = 8 at the nominal stud section','en1993.t85.stud','weld85_detail','Headed studs (Table 8.5, detail 10) are checked with EN 1994-2; select another detail here','Kopfbolzendübel (Tabelle 8.5, Detail 10) werden nach EN 1994-2 nachgewiesen; hier ein anderes Detail wählen')
a('Confirm the selected geometry, fabrication and inspection requirements, and the specified stress locations for the detail','en1993.t85.basis','weld85_basis','Confirm geometry, fabrication, inspection and stress locations of the detail in Table 8.5','Geometrie, Ausführung, Prüfung und Spannungsstellen des Details nach Tabelle 8.5 bestätigen')
each('Enter finite positive yield strength and fatigue partial factors',G,[])
a('The reinforcing end weld must be at least five times the cover-plate thickness','en1993.t85.reinforcing',['weld85_reinforcing_length','weld85_cover'],'The reinforcing weld at the end must be at least {limit} times as long as the cover plate is thick','Die Verstärkungsnaht am Ende muss mindestens {limit}-mal so lang sein, wie die Gurtlamelle dick ist',note='limit = registry row t85.7.length')
a('A cover plate thicker than 20 mm requires an end slope below 1:4','en1993.t85.slope','weld85_slope','A cover plate thicker than {limit} mm requires an end slope below {slope}','Eine Gurtlamelle über {limit} mm Dicke verlangt eine Endneigung unter {slope}',note='registry rows t85.7.thickness and t85.7.slope')
a('Detail 11 requires a butt weld with at least 80% penetration and a ground weld toe','en1993.t85.penetration','weld85_penetration','Table 8.5, detail 11 requires a butt weld penetration of at least {limit} % and a ground weld toe','Tabelle 8.5, Detail 11 verlangt eine Durchschweißung der Stumpfnaht von mindestens {limit} % und einen geschliffenen Nahtübergang',note='limit = 100 × registry row t85.11.penetration')
each('Enter finite nonnegative direct stress ranges for the checked section',[],['weld85_range','weld85_frequent'])
TH=['thermal_width','thermal_height','thermal_density','thermal_capacity','thermal_conductivity','thermal_initial']
a('invalid thermal input','en1993.thermal.input',TH+['thermal_duration','thermal_x','thermal_y','thermal_left','thermal_right','thermal_bottom','thermal_top'],'No temperature field: check “{label}”; sizes and material values must be greater than 0 and the point must lie on the plate','Kein Temperaturfeld: „{label}“ prüfen; Abmessungen und Stoffwerte müssen größer als 0 sein und der Punkt muss auf dem Blech liegen',note='solve returns one text for all inputs; it must name the failing one')
W=('The heating duration is outside the range of our model for this plate and material; shorten it or use a larger plate','Die Dauer liegt für dieses Blech und diesen Werkstoff außerhalb des Bereichs unseres Modells; kürzer wählen oder ein größeres Blech verwenden')
a('invalid thermal step','en1993.thermal.range','thermal_duration',*W); a('thermal work exceeds budget','en1993.thermal.range','thermal_duration',*W)
a('thermal grid exceeds budget','en1993.thermal.grid',[],'The calculation grid is finer than our model allows','Das Berechnungsraster ist feiner, als unser Modell zulässt',note='grid 40 × 8 is fixed in the code: no input can cause it')
a('temperature outside physical domain','en1993.thermal.temperature',['thermal_left','thermal_right','thermal_bottom','thermal_top'],'The calculated temperature falls to absolute zero or below; reduce the heat flux leaving the plate','Die berechnete Temperatur sinkt auf den absoluten Nullpunkt oder darunter; den abfließenden Wärmestrom verringern')
a('thermal calculation cancelled','en1993.thermal.cancelled',[],'The calculation was cancelled','Die Berechnung wurde abgebrochen',note='no input to correct')

sites=[]
for p in sorted(glob.glob(C+'🧮️evaluators/**/*.rs',recursive=True)):
    t=open(p).read()
    for x in e:
        if x['text'] in ('missing input {key}',): pass
        for m in re.finditer(re.escape('"'+x['text']+'"'),t):
            fn=re.findall(r'\bfn (\w+)',t[:m.start()])[-1]
            if x['where'] and x['where']!=fn: continue
            sites.append((x,os.path.relpath(p,C),t.count('\n',0,m.start())+1,fn))
            x.setdefault('sites',[]).append({'file':os.path.relpath(p,C),'line':sites[-1][2],'fn':fn})
bad=[]
lit=[l.split('\t') for l in subprocess.run(['python3',T+'en1993-refusal-literals.py',C+'🧮️evaluators'],capture_output=True,text=True,check=True).stdout.splitlines()]
have={(s[1].split('🧮️evaluators/')[1],s[0]['text']) for s in sites}
for f,l,s in lit:
    if (f,s) not in have: bad.append(('not covered',f,l,s))
cover={}
for x,f,l,fn in sites: cover.setdefault((f,l,x['text']),[]).append(fn)
bad+=[('covered twice',k) for k,v in cover.items() if len(v)>1]
allsrc=''.join(open(p).read() for p in glob.glob(C+'🧮️evaluators/**/*.rs',recursive=True))
for x in e:
    if 'sites' not in x: bad.append(('no site',x['text'],x['where']))
    for k in x['keys']:
        if k!='{key}' and k not in vocab: bad.append(('unknown key',k))
        if k!='{key}' and '"%s"'%k not in allsrc: bad.append(('key not read by code',k))
    if set(re.findall(r'\{\w+\}',x['en']))!=set(re.findall(r'\{\w+\}',x['de'])): bad.append(('holes differ',x['text']))
    if x['en']==x['de']: bad.append(('same',x['text']))
    for row in re.findall(r'registry rows? ([\w.\-]*\w)',x['note']):
        if '"%s"'%row not in allsrc: bad.append(('row not in code',row))
print(len(e),'entries',len(sites),'sites',len(lit),'literals'); [print(b) for b in bad]

def both(row,scale=''): return 'let (limit, limit_de) = both(%sfatigue("%s"));'%(scale,row)
def de_limit(s): return s.replace('{limit}','{limit_de}').replace('{slope}','{slope_de}').replace('{maximum}','{maximum_de}')
P='Refusal::out_of_range(%s, (Bound::Excluded(0.0), Bound::Unbounded))'
N='Refusal::out_of_range(%s, 0.0..)'
OUT=('“{label}” must be greater than 0','„{label}“ muss größer als 0 sein'); OUT0=('“{label}” must be at least 0','„{label}“ muss mindestens 0 sein')
RNG=('“{label}” must be at least … and at most …','„{label}“ muss mindestens … und höchstens … sein')
R=lambda key,rng,en=None,de=None:(('input.out-of-range',[key],en or RNG[0],de or RNG[1],'Refusal::out_of_range("%s", %s)'%(key,rng)))
SPLIT={
 'The wall thicknesses, section dimensions, diagonal angle or eccentricities exceed the limits in Table 8.7':[
  R('node_ti','(Bound::Excluded(0.0), Bound::Included(wall))'),R('node_t0','(Bound::Excluded(0.0), Bound::Included(wall))'),
  ('en1993.t87.wall-ratio',['node_t0','node_ti'],'The chord wall t₀ must be at least as thick as the brace wall tᵢ','Die Gurtwand t₀ muss mindestens so dick wie die Strebenwand tᵢ sein','ratio < 1'),
  R('node_chord_width','(Bound::Excluded(0.0), Bound::Included(max_width))'),R('node_chord_height','(Bound::Excluded(0.0), Bound::Unbounded)',*OUT),
  ('en1993.t87.slenderness',['node_chord_width','node_ti'],'The chord width may be at most {limit} times the brace wall tᵢ (Table 8.7)','Die Gurtbreite darf höchstens das {limit_de}-Fache der Strebenwand tᵢ betragen (Tabelle 8.7)',both('t87.slenderness')),
  ('en1993.t87.width-ratio',['node_brace_width','node_chord_width'],'The ratio of brace width to chord width must be between {limit} and 1 (Table 8.7)','Das Verhältnis von Strebenbreite zu Gurtbreite muss zwischen {limit_de} und 1 liegen (Tabelle 8.7)','let (limit, limit_de) = both(min_width_ratio);'),
  R('node_angle','fatigue("t87.angle-min")..=fatigue("t87.angle-max")'),R('node_eip','-0.5 * depth..=0.25 * depth'),R('node_eop','-factor * width..=factor * width')],
 'The joint geometry exceeds the bounds of Table {table}':[('en1993.lattice.bounds',['{%s_key}'%k],'“{label}” must be between {min} and {max} for Table {table}','„{label}“ muss für Tabelle {table} zwischen {min_de} und {max_de} liegen','caller: %s'%c) for k,c in (('beta','lattice_beta / node_beta'),('gamma','lattice_gamma / node_gamma'),('tau','lattice_tau / for the node [node_ti, node_t0], the ratio is calculated'),('angle','lattice_angle / node_angle'))],
 'Detail 15 uses fitted bolts or normal class 5.6, 8.8 or 10.9 bolts without load reversal':[
  ('input.not-offered',['detail81_bolt_type'],*CHO,'Refusal::not_offered("detail81_bolt_type", other)'),
  ('en1993.t81.bolt-reversal',['detail81_reversal'],'Table 8.1, detail 15 with normal bolts applies only without load reversal; use fitted bolts otherwise','Tabelle 8.1, Detail 15 gilt mit normalen Schrauben nur ohne Lastumkehr; sonst Passschrauben verwenden','normal bolt, reversal not none'),
  ('en1993.t81.bolt-class',['detail81_bolt_grade'],'Table 8.1, detail 15 with normal bolts applies to the classes 5.6, 8.8 and 10.9','Tabelle 8.1, Detail 15 gilt mit normalen Schrauben für die Klassen 5.6, 8.8 und 10.9','normal bolt, other class')],
 'Detail 2 requires attachment length over 100 mm and angle below 45°':[
  ('en1993.t84.sloped-length',['weld84_length'],'Table 8.4, detail 2 requires a length over 100 mm','Tabelle 8.4, Detail 2 verlangt eine Länge über 100 mm','length ≤ 100; the 100 mm are a literal in the code'),
  ('en1993.t84.sloped-angle',['weld84_angle'],'Table 8.4, detail 2 requires a transition angle from 0° to below {limit}°','Tabelle 8.4, Detail 2 verlangt einen Übergangswinkel von 0° bis unter {limit_de}°',both('t84.2.angle'))],
 'Detail 3 requires a radius over 150 mm and a full-penetration reinforced weld extending beyond that radius':[
  ('en1993.t84.radius',['weld84_radius'],'Table 8.4, detail 3 requires a radius over {limit} mm','Tabelle 8.4, Detail 3 verlangt einen Radius über {limit_de} mm',both('t84.3.radius')),
  ('en1993.t84.reinforcement',['weld84_reinforced_length','weld84_radius'],'Table 8.4, detail 3 requires a full-penetration reinforcement longer than the radius','Tabelle 8.4, Detail 3 verlangt eine durchgeschweißte Verstärkungsnaht, die länger als der Radius ist','weld ≤ radius')],
 'Select a circular or rectangular hollow-section K or N joint':[('input.not-offered',[k],*CHO,'Refusal::not_offered("%s", %s)'%(k,k[5:])) for k in ('node_section','node_joint')],
 'The selected hole detail needs both edge and end distances of at least 1.5 times the bolt diameter':[('en1993.t81.edge',['{key}'],'“{label}” must be at least {limit} times the diameter d','„{label}“ muss mindestens das {limit_de}-Fache des Durchmessers d betragen','let (limit, limit_de) = both(edge); key of the loop')],
 'Where adjacent holes are present, pitching in both directions must be at least 2.5 times the bolt diameter':[('en1993.t81.pitch',['{key}'],'“{label}” must be at least {limit} times the diameter d, or 0 without a neighbouring hole','„{label}“ muss mindestens das {limit_de}-Fache des Durchmessers d betragen, oder 0 ohne benachbartes Loch','let (limit, limit_de) = both(spacing); key of the loop')],
 'heating rate outside 2 to 50 K/min':[('en1993.fire.heating-rate',['restrained_rate'],'The heating rate must be between 2 and 50 K/min; the steel law of EN 1993-1-2 applies only there','Die Aufheizrate muss zwischen 2 und 50 K/min liegen; nur dort gilt das Stahlgesetz nach EN 1993-1-2','script; call site C93-35 must stop discarding it')],
 'invalid restrained bar input':[
  ('en1993.fire.temperature',['restrained_temperature'],'The steel temperature must be at least 20 °C and below 1200 °C','Die Stahltemperatur muss mindestens 20 °C und unter 1200 °C betragen','thermal_elongation is None'),
  ('en1993.fire.steel',['restrained_e20','restrained_fy20'],'No stress-strain curve follows from this modulus of elasticity and yield strength','Aus diesem Elastizitätsmodul und dieser Streckgrenze ergibt sich keine Spannungs-Dehnungs-Linie','curve is None')]
  +[R(k,'(Bound::Excluded(0.0), Bound::Unbounded)',*OUT) for k in ('restrained_length','restrained_area')]+[R('restrained_spring','0.0..',*OUT0),
  ('en1993.fire.equilibrium',['restrained_spring','restrained_length','restrained_area'],'No equilibrium between the bar and the spring was found for these values','Für diese Werte wurde kein Gleichgewicht zwischen Stab und Feder gefunden','overflow or residual too large')],
 'invalid transient restrained bar input':[
  R('flux_bar_net','(Bound::Excluded(0.0), Bound::Unbounded)',*OUT),R('flux_bar_section','10.0..','“{label}” must be at least 10 1/m','„{label}“ muss mindestens 10 1/m sein'),R('flux_bar_duration','(Bound::Excluded(0.0), Bound::Included(7200.0))','“{label}” must be greater than 0 s and at most 7200 s','„{label}“ muss größer als 0 s und höchstens 7200 s sein'),
  ('en1993.fire.flux-rate',['flux_bar_net','flux_bar_section'],'With this heat flux and section factor the steel leaves the range of 2 to 50 K/min','Mit diesem Wärmestrom und Profilfaktor verlässt der Stahl den Bereich von 2 bis 50 K/min','rate check in the loop'),
  ('en1993.fire.flux-temperature',['flux_bar_net','flux_bar_duration'],'The steel reaches 1200 °C before the end; reduce the heat flux or the duration','Der Stahl erreicht vor dem Ende 1200 °C; Wärmestrom oder Dauer verringern','temperature check in the loop'),
  ('en1993.fire.equilibrium / en1993.fire.steel',['flux_bar_*'],'as for the restrained bar, with the keys flux_bar_*','wie beim behinderten Stab, mit den Schlüsseln flux_bar_*','refusal of solve, caller passes the keys')],
 'invalid thermal input':[R(k,'(Bound::Excluded(0.0), Bound::Unbounded)',*OUT) for k in TH]+[R('thermal_duration','0.0..',*OUT0),R('thermal_x','0.0..=width'),R('thermal_y','0.0..=height')],
 'thermal grid exceeds budget':[('none',[],'—','—','not reachable from the inputs: the grid 40 × 8 is fixed; keep it as an error of the solver, no refusal')],
 'thermal calculation cancelled':[('none',[],'—','—','not a refusal: no input to correct; keep it as an error of the solver, the catalogue never cancels')],
 'Weld convexity exceeds the {}% limit for the selected detail':[('en1993.t83.convexity',['weld83_reinforcement','weld83_weld_width'],'The weld convexity may be at most {limit} % of the weld width for this detail','Die Nahtüberhöhung darf bei diesem Detail höchstens {limit_de} % der Nahtbreite betragen','let (limit, limit_de) = both(100.0 * maximum);')],
 'The weld reinforcement is limited to 10% of the weld dimension for details 3 and 4':[R('hollow_weld_dimension','(Bound::Excluded(0.0), Bound::Unbounded)',*OUT),('en1993.t86.reinforcement',['hollow_reinforcement','hollow_weld_dimension'],'For Table 8.6, details 3 and 4 the weld reinforcement must be between 0 and {limit} % of the weld dimension','Für Tabelle 8.6, Details 3 und 4 muss die Nahtüberhöhung zwischen 0 und {limit_de} % der Nahtabmessung liegen',both('t86.reinforcement','100.0 * '))],
 'Load-carrying plate misalignment must be at most 15% of the intermediate plate thickness':[R('weld85_intermediate','(Bound::Excluded(0.0), Bound::Unbounded)',*OUT),('en1993.t85.misalignment',['weld85_misalignment','weld85_intermediate'],'The misalignment of the loaded plates must be between 0 and {limit} % of the intermediate plate thickness','Der Versatz der belasteten Bleche muss zwischen 0 und {limit_de} % der Dicke des Zwischenblechs liegen',both('t85.misalignment','100.0 * '))],
 'The reinforcing end weld must be at least five times the cover-plate thickness':[R(k,'(Bound::Excluded(0.0), Bound::Unbounded)',*OUT) for k in ('weld85_cover','weld85_reinforcing_length')]+[('en1993.t85.reinforcing',['weld85_reinforcing_length','weld85_cover'],'The reinforcing weld at the end must be at least {limit} times as long as the cover plate is thick','Die Verstärkungsnaht am Ende muss mindestens {limit_de}-mal so lang sein, wie die Gurtlamelle dick ist',both('t85.7.length'))],
}
EVID='Provide the method and applicable evidence'
SOLVER={'invalid thermal input','invalid thermal step','thermal work exceeds budget','thermal grid exceeds budget','thermal calculation cancelled','temperature outside physical domain'}
script,md=[],[]
for x in e:
    where='<br>'.join('`%s:%d`'%(s['file'].replace('🧮️evaluators/',''),s['line']) for s in x['sites'])
    def add(code,keys,en,de,how): md.append((where,code,keys,en,de,how))
    text=x['text']; note=x['note']
    if text in SPLIT:
        for part in SPLIT[text]: add(*part)
        continue
    if 'positive' in x:
        for k in x['positive']: add('input.out-of-range',[k],*OUT,'`q.positive(…)`')
        for k in x['nonNegative']: add('input.out-of-range',[k],*OUT0,'`q.non_negative(…)`')
        continue
    if text=='missing input {key}': add('input.missing',['{key}'],'The input “{label}” is missing','Die Eingabe „{label}“ fehlt','Refusal::missing(key)'); continue
    if text.startswith('Enter a finite positive value for'): add('input.out-of-range',['{key}'],*OUT,P%'key'); continue
    if text.startswith('Enter a finite nonnegative value for'): add('input.out-of-range',['{key}'],*OUT0,N%'key'); continue
    if x['code']=='value.not-an-option':
        ks=x['keys']; v=text.split('{')[1][:-1]
        add('input.not-offered',ks,'“{value}” is not offered for “{label}”{offers}','„{value}“ wird für „{label}“ nicht angeboten{offers}','Refusal::not_offered(%s, %s)'%(('"%s"'%ks[0]) if len(ks)==1 else v+'_key',v)+('' if len(ks)==1 else '; caller passes the key')); continue
    if x['code']=='en1993.lattice.vertical': add(x['code'],['{member_key}'],x['en'],x['de'],'caller: lattice_member / node_member'); continue
    if x['code']=='en1993.t85.l50': add(x['code'],['{length_key}'],x['en'],x['de'],'caller: weld85_length / weld83_length'); continue
    if text.startswith(EVID): add(x['code'],['{key}'],x['en'],x['de'],'first unknown of '+', '.join(x['keys'])); continue
    if x['code']=='en1993.angle.input': add(x['code'],['{key}'],x['en'],x['de'],'angle_resistance returns the failing one of '+', '.join(x['keys'])); continue
    en,de=x['en'],de_limit(x['de']); how='script'
    rows=re.findall(r'registry rows? ([\w.\-]*\w)(?: and ([\w.\-]*\w))?',note)
    if '{slope}' in en: how='script, then both(…) of `t85.7.thickness` as limit and `t85.7.slope` as slope'
    elif '{maximum}' in en: how='script, then `let maximum_de = both(maximum).1;`'
    elif '{limit}' in en: how='script, then `%s`'%both(rows[0][0],'100.0 * ' if '100 ×' in note else '')
    if text in SOLVER: how='refusal raised in thermal_plate_case from the typed error of the solver'
    else: script.append(dict(old=text,code=x['code'],keys=x['keys'],en=en,de=de,sites=x['sites']))
    add(x['code'],x['keys'],en,de,how)
for s in script+[dict(old=r[1],keys=r[2],en=r[3],de=r[4]) for r in md]:
    he,hd=(set(re.findall(r'\{(\w+)\}',s[k])) for k in ('en','de'))
    if {h.replace('_de','') for h in hd}!=he: print('holes',s['old'],he,hd)
    for k in s['keys']:
        if '{' not in k and '*' not in k and k not in vocab: print('key',k)
    if s['en']==s['de']!='—': print('same',s['old'])
json_out='[\n'+',\n'.join('  '+json.dumps(x,ensure_ascii=False) for x in script)+'\n]\n'
open(T+'en1993-refusal-texts.json','w').write(json_out)
cell=lambda s:s.replace('|','\\|')
def table(rows): return '| Place | code | fields | EN | DE | how |\n|---|---|---|---|---|---|\n'+'\n'.join('| '+' | '.join((w,'`%s`'%c,', '.join('`%s`'%k for k in ks) or 'none',cell(en),cell(de),cell(h)))+' |' for w,c,ks,en,de,h in rows)+'\n'
is_script=lambda r:r[5].startswith('script')
n=lambda f:sum(len(x['sites']) for x in e if f(x))
st={s['old'] for s in script}
total=n(lambda x:True); byscript=sum(len(s['sites']) for s in script)
open(T+'refusals-en1993.md','w').write(open(T+'en1993-refusal-head.md').read().replace('@total',str(total)).replace('@script',str(byscript)).replace('@hand',str(total-byscript))+'\n## Placed by the script\n\n'+table([r for r in md if is_script(r)])+'\n## By hand\n\n'+table([r for r in md if not is_script(r)]))
print('script',len(script),'texts',byscript,'sites; by hand',total-byscript,'sites; rows',len(md))
