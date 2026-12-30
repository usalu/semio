import json
N='/private/tmp/claude-501/s/799435770485/scratchpad/conv/new/📇️catalogue/'
O='input.out-of-range'; X='input.not-offered'; M='input.missing'
R=[]
def c(e,set_,code,fields,en=None,de=None): R.append({"entry":"C93-"+str(e),"set":set_,"code":code,"fields":fields,**({"en":en,"de":de} if en else {})})
D={"hot_spot_detail":"no-such-option"}
c(16,D,X,["hot_spot_detail"],"“no-such-option” is not offered for “Weld detail from Table B.1”","„no-such-option“ wird für „Schweißdetail aus Tabelle B.1“ nicht angeboten")
c(16,{"hot_spot_crack":"root"},"en1993.hot-spot.crack",["hot_spot_crack"])
c(16,{"hot_spot_basis":"unconfirmed"},"en1993.hot-spot.basis",["hot_spot_basis"])
c(16,{"hot_spot_angle":61.0},"en1993.hot-spot.angle",["hot_spot_angle"],"from 0° to 60°".replace("from ","of "),"von 0° bis 60°")
c(16,{"hot_spot_range":-1.0},O,["hot_spot_range"],"must be at least 0 ","muss mindestens 0 ")
c(16,{"fy":0.0},O,["fy"],"“Yield strength fy” must be greater than 0 ","„Streckgrenze fy“ muss größer als 0 ")
c(17,{"lattice_beta":0.7},"en1993.lattice.bounds",["lattice_beta"],"For Table 4.1 “Joint width parameter β” must be between 0.3 and 0.6","Für Tabelle 4.1 muss „Knotenbreitenparameter β“ zwischen 0,3 und 0,6 liegen")
c(17,{"lattice_tau":0.2},"en1993.lattice.bounds",["lattice_tau"],"the wall ratio τ = tᵢ/t₀ must be between 0.25 and 1","das Wanddickenverhältnis τ = tᵢ/t₀ zwischen 0,25 und 1 liegen")
c(17,{"lattice_member":"vertical"},"en1993.lattice.vertical",["lattice_member","lattice_joint"])
c(17,{"lattice_joint":"no-such-option"},X,["lattice_joint"])
c(17,{"delta_sigma_c":0.0},O,["delta_sigma_c"])
c(18,{"runway_location":"throat"},"en1993.runway.web",["runway_location"])
c(18,{"runway_detail":"fillet"},"en1993.runway.throat",["runway_location"])
c(19,{"deck_open_thickness":0.0},O,["deck_open_thickness"])
c(20,{"deck_cross_equivalence":0.0},O,["deck_cross_equivalence"])
c(21,{"closed_connection_detail":"no-such-option"},X,["closed_connection_detail"])
c(21,{"closed_geometry":"unconfirmed"},"en1993.closed.basis",["closed_geometry"])
c(23,{"closed_splice_thickness":0.0},O,["closed_splice_thickness"])
c(24,{"closed_weld_gap":3.0},"en1993.closed.fit-up",["closed_weld_gap"],"at most 0.5 mm","höchstens 0,5 mm")
c(25,{"node_t0":9.0},O,["node_t0"],"“Chord wall t₀” must be greater than 0 mm and at most 8 mm","„Gurtwand t₀“ muss größer als 0 mm und höchstens 8 mm sein")
c(25,{"node_ti":9.0},O,["node_ti"])
c(25,{"node_t0":3.0},"en1993.t87.wall-ratio",["node_t0","node_ti"])
c(25,{"node_chord_width":201.0},O,["node_chord_width"],"at most 200 mm","höchstens 200 mm")
c(25,{"node_chord_height":0.0},O,["node_chord_height"])
c(25,{"node_chord_width":104.0},"en1993.t87.slenderness",["node_chord_width","node_ti"],"at most 25 times","höchstens das 25-Fache")
c(25,{"node_brace_width":30.0},"en1993.t87.width-ratio",["node_brace_width","node_chord_width"],"between 0.4 and 1","zwischen 0,4 und 1")
c(25,{"node_angle":30.0},O,["node_angle"])
c(25,{"node_eip":30.0},O,["node_eip"],"at least -48 mm and at most 24 mm","mindestens -48 mm und höchstens 24 mm")
c(25,{"node_eop":2.0},O,["node_eop"],"at most 1.92 mm","höchstens 1,92 mm")
c(25,{"node_gap":5.0},"en1993.t87.gap",["node_gap"])
c(25,{"node_joint":"overlap-k","node_overlap":0.2},"en1993.t87.overlap",["node_overlap"],"from 0.3 to 1","von 0,3 bis 1")
c(25,{"node_joint":"no-such-option"},X,["node_joint"])
c(25,{"node_section":"no-such-option"},X,["node_section"])
c(25,{"node_member":"vertical"},"en1993.t87.member",["node_member","node_joint"])
c(25,{"node_stress_basis":"pinned","node_beta":0.3},"en1993.lattice.bounds",["node_beta"],"For Table 4.2 “Pinned model parameter β”","Für Tabelle 4.2 muss „Geometrieparameter β für das Gelenkmodell“")
c(25,{"node_stress_basis":"pinned","node_ti":1.4,"node_chord_width":34.0,"node_chord_height":34.0,"node_brace_width":20.0,"node_gap":13.0},"en1993.lattice.bounds",["node_ti","node_t0"])
c(26,{"hollow_wall":13.0},"en1993.t86.wall",["hollow_wall"],"up to 12.5 mm","bis 12,5 mm")
c(26,{"hollow_diameter":200.0},"en1993.t86.diameter",["hollow_diameter"],"below 200 mm","unter 200 mm")
c(26,{"hollow_detail":"chs-butt","hollow_reinforcement":0.9},"en1993.t86.reinforcement",["hollow_reinforcement","hollow_weld_dimension"],"between 0 and 10 %","zwischen 0 und 10 %")
c(26,{"hollow_detail":"slotted","hollow_slot_angle":181.0},"en1993.t86.slot-angle",["hollow_slot_angle"])
c(26,{"hollow_detail":"non-load-bearing","hollow_attachment_width":101.0},"en1993.t86.attachment",["hollow_attachment_width"])
c(26,{"hollow_detail":"chs-fillet-endplate","hollow_wall":9.0},"en1993.t86.endplate-wall",["hollow_wall"],"up to 8 mm","bis 8 mm")
c(27,{"weld85_detail":"stud"},"en1993.t85.stud",["weld85_detail"])
c(27,{"weld85_misalignment":4.0},"en1993.t85.misalignment",["weld85_misalignment","weld85_intermediate"],"between 0 and 15 %","zwischen 0 und 15 %")
c(27,{"weld85_length":50.0},"en1993.t85.l50",["weld85_length"])
c(27,{"weld85_plate":0.0},O,["weld85_plate"])
c(27,{"weld85_detail":"lap-main","weld85_end_distance":9.0},"en1993.t85.end",["weld85_end_distance"],"at least 10 mm","mindestens 10 mm")
c(27,{"weld85_detail":"cover-reinforced","weld85_reinforcing_length":79.0},"en1993.t85.reinforcing",["weld85_reinforcing_length","weld85_cover"],"at least 5 times","mindestens 5-mal")
c(27,{"weld85_detail":"cover-reinforced","weld85_cover":21.0,"weld85_reinforcing_length":105.0,"weld85_slope":0.25},"en1993.t85.slope",["weld85_slope"],"thicker than 20 mm requires an end slope below 0.25","über 20 mm Dicke verlangt eine Endneigung unter 0,25")
c(27,{"weld85_detail":"ring-butt","weld85_penetration":0.7},"en1993.t85.penetration",["weld85_penetration"],"at least 80 %","mindestens 80 %")
c(28,{"weld84_thickness":25.0},"en1993.t84.thinner",["weld84_thickness","weld84_height"])
c(28,{"weld84_detail":"sloped","weld84_length":100.0},"en1993.t84.sloped-length",["weld84_length"])
c(28,{"weld84_detail":"sloped","weld84_length":110.0,"weld84_angle":45.0},"en1993.t84.sloped-angle",["weld84_angle"],"below 45°","unter 45°")
c(28,{"weld84_detail":"gusset-reinforced","weld84_radius":150.0},"en1993.t84.radius",["weld84_radius"],"over 150 mm","über 150 mm")
c(28,{"weld84_detail":"gusset-reinforced","weld84_reinforced_length":160.0},"en1993.t84.reinforcement",["weld84_reinforced_length","weld84_radius"])
c(28,{"weld84_detail":"transverse","weld84_length":81.0},"en1993.t84.length",["weld84_length"])
c(29,{"weld83_detail":"ground-tapered","weld83_slope":0.3},"en1993.t83.taper",["weld83_slope"],"at most 0.25","höchstens 0,25")
c(29,{"weld83_detail":"profile-plate","weld83_reinforcement":1.6},"en1993.t83.convexity",["weld83_reinforcement","weld83_weld_width"],"at most 10 %","höchstens 10 %")
c(29,{"weld83_detail":"unequal-section","weld83_thicker":20.0},"en1993.t83.thicker",["weld83_thicker","weld83_thickness"])
c(29,{"weld83_detail":"intersecting-rounded"},"en1993.t83.reference",["weld83_cross_reference"])
c(29,{"weld83_detail":"intersecting-rounded","weld83_cross_reference":"table85","weld83_length":50.0},"en1993.t85.l50",["weld83_length"])
c(29,{"weld83_detail":"backed","weld83_end_distance":10.0},"en1993.t83.use-16",["weld83_detail","weld83_fit","weld83_end_distance"],"within 10 mm","höchstens 10 mm")
c(29,{"weld83_detail":"backed-lower-class"},"en1993.t83.not-16",["weld83_detail","weld83_fit","weld83_end_distance"])
c(30,{"weld82_detail":"two-sided-stops"},"en1993.t82.stops",["weld82_stop","weld82_detail"])
c(30,{"weld82_stop":"ordinary"},"en1993.t82.no-stops",["weld82_stop","weld82_detail"])
c(30,{"weld82_detail":"cope-hole","weld82_cope_height":60.0},"en1993.t82.cope-limit",["weld82_cope_basis"],"exactly 60 mm","genau 60 mm")
c(30,{"weld82_detail":"cope-hole","weld82_cope_height":70.0,"weld82_attachment_thickness":30.0},"en1993.t82.cope-attachment",["weld82_attachment_thickness","weld82_attachment_height"])
c(30,{"weld82_detail":"intermittent","weld82_gap":151.0},"en1993.t82.gap",["weld82_gap","weld82_web_height"],"at most 2.5","höchstens 2,5")
c(31,{"detail81_detail":"holes","detail81_end_parallel":29.0},"en1993.t81.edge",["detail81_end_parallel"],"“Edge distance e1 parallel to the load” must be at least 1.5 times","„Randabstand e1 in Kraftrichtung“ muss mindestens das 1,5-Fache")
c(31,{"detail81_detail":"holes","detail81_pitch_transverse":40.0},"en1993.t81.pitch",["detail81_pitch_transverse"],"at least 2.5 times","mindestens das 2,5-Fache")
c(31,{"detail81_detail":"bolt-shear","detail81_threads":"inside"},"en1993.t81.threads",["detail81_threads"])
c(31,{"detail81_detail":"bolt-shear","detail81_reversal":"present"},"en1993.t81.bolt-reversal",["detail81_reversal","detail81_bolt_type"])
c(31,{"detail81_detail":"bolt-shear","detail81_bolt_grade":"other"},"en1993.t81.bolt-class",["detail81_bolt_grade"])
c(31,{"detail81_detail":"bolt-shear","detail81_bolt_type":"no-such-option"},X,["detail81_bolt_type"])
c(31,{"detail81_detail":"clearance-no-preload","detail81_reversal":"present"},"en1993.t81.reversal",["detail81_reversal"])
E32="en1993.fatigue-method.evidence"
c(32,{"fatigue_method":"unknown"},E32,["fatigue_method"]); c(32,{"fatigue_rapid_failure":"unknown"},E32,["fatigue_rapid_failure"]); c(32,{"fatigue_lifetime_maintenance":None},E32,["fatigue_lifetime_maintenance"])
c(32,{"fatigue_maintenance_record":" "},E32,["fatigue_maintenance_record"],"enter “Inspection and maintenance programme reference”","„Referenz des Inspektions- und Instandhaltungsprogramms“ angeben"); c(32,{"fatigue_tolerance_basis":"none"},E32,["fatigue_tolerance_basis"])
c(33,{"angle_one_leg_basis":"unconfirmed"},"en1993.angle.basis",["angle_one_leg_basis"])
c(33,{"angle_one_leg_source":" "},M,["angle_one_leg_source"]); c(33,{"angle_one_leg_net_area":None},M,["angle_one_leg_net_area"]); c(33,{"angle_one_leg_count":"no-such-option"},X,["angle_one_leg_count"])
c(33,{"angle_one_leg_count":"one","angle_one_leg_edge":0.011},"en1993.angle.edge",["angle_one_leg_edge","angle_one_leg_d0"]); c(33,{"angle_one_leg_demand":-1.0},O,["angle_one_leg_demand"])
c(34,{"thermal_width":-1.0},O,["thermal_width"]); c(34,{"thermal_x":0.8},O,["thermal_x"],"at most 0.75 m","höchstens 0,75 m"); c(34,{"thermal_density":None},M,["thermal_density"])
c(33,{"angle_one_leg_pitch":1.0e308,"angle_one_leg_d0":1.0e-308},"input.inconsistent",["angle_one_leg_pitch","angle_one_leg_d0"])
c(31,{"detail81_detail":"rolled-shear","detail81_first_moment":1.0e200,"detail81_shear_force":1.0e200},"input.inconsistent",["detail81_first_moment","detail81_inertia","detail81_thickness","detail81_shear_force","detail81_frequent_force"])
FL=["thermal_left","thermal_right","thermal_bottom","thermal_top"]
c(34,{"thermal_left":-1000000.0,"thermal_duration":2000.0},"en1993.thermal.temperature",FL); c(34,{"thermal_duration":7200.0},"en1993.thermal.range",["thermal_duration","thermal_width","thermal_height"])
c(35,{"restrained_rate":51.0},"en1993.fire.heating-rate",["restrained_rate"]); c(35,{"restrained_temperature":1200.0},"en1993.fire.temperature",["restrained_temperature"])
c(35,{"restrained_e20":1.0e9,"restrained_fy20":1.5e9},"en1993.fire.steel",["restrained_e20","restrained_fy20"]); c(35,{"restrained_source":""},M,["restrained_source"]); c(35,{"restrained_length":0.0},O,["restrained_length"])
FB=["flux_bar_net","flux_bar_section","flux_bar_duration"]
c(36,{"flux_bar_section":9.0},O,["flux_bar_section"]); c(36,{"flux_bar_net":100.0},"en1993.fire.heating-rate",FB); c(36,{"flux_bar_net":8000.0,"flux_bar_duration":7200.0},"en1993.fire.temperature",FB); c(36,{"flux_bar_duration":7201.0},O,["flux_bar_duration"],"at most 7200","höchstens 7200")
open(N+'🧪️tests/refusals.json','w').write('{\n  "cases": [\n'+',\n'.join('    '+json.dumps(x,ensure_ascii=False) for x in R)+'\n  ]\n}\n'); print(len(R),'cases',len({x['code'] for x in R}),'codes')
p=N+'🧪️tests/🔬️unit/🦀️.rs'; t=open(p).read().rstrip('\n')
t+='''

#[test]
fn every_refusal_names_the_input_to_correct_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../📇️catalogue/🧪️tests/refusals.json")).expect("refusal fixture");
    let mut wrong = Vec::new();
    for row in fixture["cases"].as_array().expect("cases") {
        let id = row["entry"].as_str().expect("entry");
        let entry = ENTRIES.iter().find(|entry| entry.id == id).expect("catalogue entry");
        let mut case = design_case::seed::<En1993Cases>(&case_entry(entry), "refused");
        for (key, value) in row["set"].as_object().expect("set") {
            match value {
                serde_json::Value::Number(number) => drop(case.values.numbers.insert(key.clone(), number.as_f64().expect("number"))),
                serde_json::Value::String(text) => drop(case.values.texts.insert(key.clone(), text.clone())),
                _ => {
                    case.values.numbers.remove(key);
                    case.values.texts.remove(key);
                }
            }
        }
        let Some(refusal) = (entry.eval)(&Inputs(&case)).err() else {
            wrong.push(format!("{row}: not refused"));
            continue;
        };
        let fields: Vec<&str> = row["fields"].as_array().expect("fields").iter().filter_map(|field| field.as_str()).collect();
        let copy = refusal.copy::<En1993Cases>(id);
        let says = |text: &str, key: &str| row[key].as_str().map_or(true, |part| text.contains(part));
        if Some(refusal.code) != row["code"].as_str() || refusal.fields != fields || copy.en == copy.de || copy.de.contains('{') || !says(&copy.en, "en") || !says(&copy.de, "de") {
            wrong.push(format!("{row}: {refusal}; {} / {}", copy.en, copy.de));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\\n"));
}

#[test]
fn a_refused_fire_or_thermal_case_shows_the_refusal_itself() {
    for (id, key, value, said) in [("C93-34", "thermal_width", -1.0, "Länge in x-Richtung"), ("C93-35", "restrained_rate", 51.0, "2 und 50 K/min"), ("C93-36", "flux_bar_section", 9.0, "Bemessungsprofilfaktor")] {
        let entry = design_case::entry::<En1993Cases>(id).expect("catalogue entry");
        let mut case = design_case::seed::<En1993Cases>(&entry, "refused");
        case.values.numbers.insert(key.into(), value);
        let rows = En1993Cases::evaluate(&entry, AnnexChoice::De, &case);
        assert_eq!(rows.len(), 1, "{id}");
        assert!(rows[0].explanation.de.contains(said), "{id}: {}", rows[0].explanation.de);
        assert_eq!(rows[0].remedies[0].target.path, format!("cases[id=refused].numbers[id={key}].value"), "{id}");
    }
}

#[test]
fn every_refused_row_reads_in_both_languages_and_names_an_input() {
    semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<En1993Cases>();
}
'''
open(p,'w').write(t)
