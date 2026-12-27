//! 🗣️ Process 3d play app — the single `app_labels!` block plus the locale resolver every taxonomy
//! node reaches for. Deliberately ONE block for the whole app (never split per window/panel).

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the 3D app; one field per label makes every locale combination compile-checked.
    pub struct Process3dLabels {
        stock: native_en "Stock", native_de "Rohteil", reuse_en "Stock", reuse_de "Rohteil";
        steps: native_en "Steps", native_de "Schritte", reuse_en "Steps", reuse_de "Schritte";
        engagement_hint: native_en "back, forward, all", native_de "zurück, vorwärts, alle", reuse_en "back, forward, all", reuse_de "zurück, vorwärts, alle";
        select: native_en "Select", native_de "Auswählen", reuse_en "Select", reuse_de "Auswählen";
        cut: native_en "Cut", native_de "Schnitt", reuse_en "Cut", reuse_de "Schnitt";
        drill: native_en "Drill", native_de "Bohrung", reuse_en "Drill", reuse_de "Bohrung";
        attach: native_en "Attach", native_de "Anbau", reuse_en "Attach", reuse_de "Anbau";
        push_cut: native_en "Push Cut", native_de "Schnitt (Drücken)", reuse_en "Push Cut", reuse_de "Schnitt (Drücken)";
        pull_attach: native_en "Pull Attach", native_de "Anbau (Ziehen)", reuse_en "Pull Attach", reuse_de "Anbau (Ziehen)";
        enabled: native_en "Enabled", native_de "Aktiviert", reuse_en "Enabled", reuse_de "Aktiviert";
        volume: native_en "Volume", native_de "Volumen", reuse_en "Volume", reuse_de "Volumen";
        label_field: native_en "Label", native_de "Bezeichnung", reuse_en "Label", reuse_de "Bezeichnung";
        no_selection: native_en "No selection", native_de "Keine Auswahl", reuse_en "No selection", reuse_de "Keine Auswahl";
        remove: native_en "Remove", native_de "Entfernen", reuse_en "Remove", reuse_de "Entfernen";
        provenance: native_en "Made By", native_de "Erstellt von", reuse_en "Made By", reuse_de "Erstellt von";
        validation_warning: native_en "Warning", native_de "Warnung", reuse_en "Warning", reuse_de "Warnung";
        source: native_en "Source", native_de "Quelle", reuse_en "Source", reuse_de "Quelle";
        window_main: native_en "Workpiece", native_de "Werkstück", reuse_en "Workpiece", reuse_de "Werkstück";
        moist_curing_time: native_en "Moist curing time", native_de "Feuchtnachbehandlungszeit", reuse_en "Moist curing time", reuse_de "Feuchtnachbehandlungszeit";
        countersink: native_en "Countersink", native_de "Senkung", reuse_en "Countersink", reuse_de "Senkung";
        air_bend: native_en "Air Bend", native_de "Freibiegen", reuse_en "Air Bend", reuse_de "Freibiegen";
        table_rip: native_en "Table Rip", native_de "Tischsägen-Längsschnitt", reuse_en "Table Rip", reuse_de "Tischsägen-Längsschnitt";
        table_rip_pick: native_en "Choose a clear rip station on timber", native_de "Eine freie Längsschnittstelle auf Holz wählen", reuse_en "Choose a clear rip station on timber", reuse_de "Eine freie Längsschnittstelle auf Holz wählen";
        table_rip_invalid: native_en "Choose a clear timber rip", native_de "Einen freien Holz-Längsschnitt wählen", reuse_en "Choose a clear timber rip", reuse_de "Einen freien Holz-Längsschnitt wählen";
        wire_crosscut: native_en "Diamond Wire Crosscut", native_de "Diamantseiltrennschnitt", reuse_en "Diamond Wire Crosscut", reuse_de "Diamantseiltrennschnitt";
        wire_pick: native_en "Choose a clear station on cured concrete", native_de "Eine freie Trennstelle auf erhärtetem Beton wählen", reuse_en "Choose a clear station on cured concrete", reuse_de "Eine freie Trennstelle auf erhärtetem Beton wählen";
        wire_invalid: native_en "Choose a clear concrete crosscut", native_de "Eine freie Betontrennstelle wählen", reuse_en "Choose a clear concrete crosscut", reuse_de "Eine freie Betontrennstelle wählen";
        cold_saw_crosscut: native_en "Cold Saw Crosscut", native_de "Kaltkreissägetrennschnitt", reuse_en "Cold Saw Crosscut", reuse_de "Kaltkreissägetrennschnitt";
        cold_saw_pick: native_en "Choose a square cut station on mild steel", native_de "Rechtwinklige Trennstelle auf Baustahl wählen", reuse_en "Choose a square cut station on mild steel", reuse_de "Rechtwinklige Trennstelle auf Baustahl wählen";
        sliding_miter: native_en "Sliding Miter", native_de "Zugkappschnitt", reuse_en "Sliding Miter", reuse_de "Zugkappschnitt";
        sliding_miter_pick: native_en "Choose a miter station on timber", native_de "Gehrungsstelle auf Holz wählen", reuse_en "Choose a miter station on timber", reuse_de "Gehrungsstelle auf Holz wählen";
        sliding_miter_invalid: native_en "Choose a clear miter on timber", native_de "Einen freien Gehrungsschnitt auf Holz wählen", reuse_en "Choose a clear miter on timber", reuse_de "Einen freien Gehrungsschnitt auf Holz wählen";
        thicknesser_pass: native_en "Plane to Thickness", native_de "Auf Dicke hobeln", reuse_en "Plane to Thickness", reuse_de "Auf Dicke hobeln";
        jointer_pass: native_en "Joint Face", native_de "Abrichten", reuse_en "Joint Face", reuse_de "Abrichten";
        pocket_jig: native_en "Pocket Hole", native_de "Taschenloch", reuse_en "Pocket Hole", reuse_de "Taschenloch";
        pocket_jig_pick: native_en "Choose the timber face for the pocket-hole jig", native_de "Holzfläche für die Taschenlochlehre wählen", reuse_en "Choose the timber face for the pocket-hole jig", reuse_de "Holzfläche für die Taschenlochlehre wählen";
        wall_saw_pick: native_en "Author the panel supports and rail", native_de "Plattenauflagen und Schiene angeben", reuse_en "Author the panel supports and rail", reuse_de "Plattenauflagen und Schiene angeben";
        palletizer: native_en "Palletize Layer", native_de "Lage palettieren", reuse_en "Palletize Layer", reuse_de "Lage palettieren";
        planer_pick: native_en "Choose the timber face for the complete planer feed", native_de "Holzfläche für den vollständigen Hobelvorschub wählen", reuse_en "Choose the timber face for the complete planer feed", reuse_de "Holzfläche für den vollständigen Hobelvorschub wählen";
        orbital_sand: native_en "Modeled Sand Coverage", native_de "Modellierte Schleifabdeckung", reuse_en "Modeled Sand Coverage", reuse_de "Modellierte Schleifabdeckung";
        pillar_counterbore: native_en "Piloted Counterbore", native_de "Geführte Zylindersenkung", reuse_en "Piloted Counterbore", reuse_de "Geführte Zylindersenkung";
        wall_chaser: native_en "Twin Kerf Wall Chaser", native_de "Mauernutfräse mit zwei Schnitten", reuse_en "Twin Kerf Wall Chaser", reuse_de "Mauernutfräse mit zwei Schnitten";
        wall_chaser_pick: native_en "Choose an unobstructed concrete top-face datum.", native_de "Einen freien Bezugspunkt auf der Betonoberseite wählen.", reuse_en "Choose an unobstructed concrete top-face datum.", reuse_de "Einen freien Bezugspunkt auf der Betonoberseite wählen.";
        hollow_chisel_mortise: native_en "Hollow-Chisel Mortise", native_de "Hohlmeißel-Stemmung", reuse_en "Hollow-Chisel Mortise", reuse_de "Hohlmeißel-Stemmung";
        nail_gun_contact: native_en "Contact Nail Gun", native_de "Kontaktnagler", reuse_en "Contact Nail Gun", reuse_de "Kontaktnagler";
        screw_gun_drive: native_en "Piloted Wood Screw", native_de "Vorgebohrte Holzschraube", reuse_en "Piloted Wood Screw", reuse_de "Vorgebohrte Holzschraube";
        biscuit_slot: native_en "Biscuit Slot", native_de "Flachdübelnut", reuse_en "Biscuit Slot", reuse_de "Flachdübelnut";
        biscuit_pick: native_en "Choose the timber edge at the blade height.", native_de "Die Holzkante auf Blatthöhe wählen.", reuse_en "Choose the timber edge at the blade height.", reuse_de "Die Holzkante auf Blatthöhe wählen.";
        forstner_bore: native_en "Forstner Bore", native_de "Forstnerbohrung", reuse_en "Forstner Bore", reuse_de "Forstnerbohrung";
        forstner_pick: native_en "Choose an unobstructed position on the timber top face.", native_de "Eine freie Position auf der Holzoberseite wählen.", reuse_en "Choose an unobstructed position on the timber top face.", reuse_de "Eine freie Position auf der Holzoberseite wählen.";
        diamond_power: native_en "Diamond Power Crosscut", native_de "Diamanttrennschnitt", reuse_en "Diamond Power Crosscut", reuse_de "Diamanttrennschnitt";
        angle_grinder_parting: native_en "Abrasive Grinder Parting", native_de "Trennschleifschnitt", reuse_en "Abrasive Grinder Parting", reuse_de "Trennschleifschnitt";
        circular_crosscut: native_en "Circular Crosscut", native_de "Handkreissägetrennschnitt", reuse_en "Circular Crosscut", reuse_de "Handkreissägetrennschnitt";
        circular_pick: native_en "Choose a crosscut station on timber", native_de "Trennstelle auf Holz wählen", reuse_en "Choose a crosscut station on timber", reuse_de "Trennstelle auf Holz wählen";
        chain_crosscut: native_en "Chain Crosscut", native_de "Kettentrennschnitt", reuse_en "Chain Crosscut", reuse_de "Kettentrennschnitt";
        chain_pick: native_en "Choose a clear crosscut station", native_de "Eine freie Trennstelle wählen", reuse_en "Choose a clear crosscut station", reuse_de "Eine freie Trennstelle wählen";
        horizontal_band: native_en "Horizontal Band Crosscut", native_de "Horizontalbandsägeschnitt", reuse_en "Horizontal Band Crosscut", reuse_de "Horizontalbandsägeschnitt";
        horizontal_band_pick: native_en "Choose a crosscut station on a mild-steel bar", native_de "Trennstelle auf einem Baustahlprofil wählen", reuse_en "Choose a crosscut station on a mild-steel bar", reuse_de "Trennstelle auf einem Baustahlprofil wählen";
        plunge_groove: native_en "Stopped Groove", native_de "Tauch-Nut", reuse_en "Stopped Groove", reuse_de "Tauch-Nut";
        plunge_pick_start: native_en "Choose the groove start on the timber face", native_de "Nutanfang auf der Holzoberfläche wählen", reuse_en "Choose the groove start on the timber face", reuse_de "Nutanfang auf der Holzoberfläche wählen";
        plunge_pick_end: native_en "Choose the groove end on the same face", native_de "Nutende auf derselben Oberfläche wählen", reuse_en "Choose the groove end on the same face", reuse_de "Nutende auf derselben Oberfläche wählen";
        plunge_invalid: native_en "Choose two points within the saw's safe travel", native_de "Zwei Punkte innerhalb des sicheren Sägewegs wählen", reuse_en "Choose two points within the saw's safe travel", reuse_de "Zwei Punkte innerhalb des sicheren Sägewegs wählen";
        dado_cut: native_en "Dado Groove", native_de "Nut", reuse_en "Dado Groove", reuse_de "Nut";
        requires_dado_fence: native_en "Choose the groove line on the top face", native_de "Die Nutlinie auf der Oberseite wählen", reuse_en "Choose the groove line on the top face", reuse_de "Die Nutlinie auf der Oberseite wählen";
        move_member: native_en "Move Member", native_de "Bauteil verschieben", reuse_en "Move Member", reuse_de "Bauteil verschieben";
        member_move_invalid: native_en "Choose one unjoined prepared member and enter a clear, nonzero offset", native_de "Ein unverbundenes vorbereitetes Bauteil auswählen und einen freien Versatz eingeben", reuse_en "Choose one unjoined prepared member and enter a clear, nonzero offset", reuse_de "Ein unverbundenes vorbereitetes Bauteil auswählen und einen freien Versatz eingeben";
        place_member: native_en "Place Member", native_de "Bauteil platzieren", reuse_en "Place Member", reuse_de "Bauteil platzieren";
        twist_drill: native_en "Twist Drill", native_de "Spiralbohren", reuse_en "Twist Drill", reuse_de "Spiralbohren";
        requires_twist_entry: native_en "Choose a clear entry point on the top face", native_de "Einen freien Eintrittspunkt auf der Oberseite wählen", reuse_en "Choose a clear entry point on the top face", reuse_de "Einen freien Eintrittspunkt auf der Oberseite wählen";
        blind_rivet: native_en "Blind Rivet", native_de "Blindniet", reuse_en "Blind Rivet", reuse_de "Blindniet";
        requires_rivet_bores: native_en "Select two contacting sheets with aligned through-bores", native_de "Zwei anliegende Bleche mit fluchtenden Durchgangsbohrungen wählen", reuse_en "Select two contacting sheets with aligned through-bores", reuse_de "Zwei anliegende Bleche mit fluchtenden Durchgangsbohrungen wählen";
        spot_weld: native_en "Spot Weld", native_de "Punktschweißen", reuse_en "Spot Weld", reuse_de "Punktschweißen";
        requires_weld_contact: native_en "Select two contacting mild-steel sheets", native_de "Zwei anliegende Baustahlbleche wählen", reuse_en "Select two contacting mild-steel sheets", reuse_de "Zwei anliegende Baustahlbleche wählen";
        member_material: native_en "Material", native_de "Werkstoff", reuse_en "Material", reuse_de "Werkstoff";
        through_profile: native_en "Through Profile", native_de "Trennkontur", reuse_en "Through Profile", reuse_de "Trennkontur";
        profile_process: native_en "Cutting Process", native_de "Schneidverfahren", reuse_en "Cutting Process", reuse_de "Schneidverfahren";
        profile_edge_start: native_en "Edge Start", native_de "Kantenstart", reuse_en "Edge Start", reuse_de "Kantenstart";
        annular_drill: native_en "Annular Drill", native_de "Ringbohren", reuse_en "Annular Drill", reuse_de "Ringbohren";
        annular_wall: native_en "Cutter Wall", native_de "Bohrerwandstärke", reuse_en "Cutter Wall", reuse_de "Bohrerwandstärke";
        annular_stroke: native_en "Cutting Stroke", native_de "Bohrhub", reuse_en "Cutting Stroke", reuse_de "Bohrhub";
        annular_material: native_en "Required Material", native_de "Erforderlicher Werkstoff", reuse_en "Required Material", reuse_de "Erforderlicher Werkstoff";
        band_saw_curve: native_en "Band Saw Contour", native_de "Bandsägenkontur", reuse_en "Band Saw Contour", reuse_de "Bandsägenkontur";
        die_opening: native_en "Die Opening", native_de "Gesenköffnung", reuse_en "Die Opening", reuse_de "Gesenköffnung";
        bend_length: native_en "Bend Length", native_de "Biegelänge", reuse_en "Bend Length", reuse_de "Biegelänge";
        max_stroke: native_en "Maximum Stroke", native_de "Maximalhub", reuse_en "Maximum Stroke", reuse_de "Maximalhub";
        bend_radius: native_en "Inside Bend Radius", native_de "Biegeinnenradius", reuse_en "Inside Bend Radius", reuse_de "Biegeinnenradius";
        bend_angle: native_en "Bend Angle", native_de "Biegewinkel", reuse_en "Bend Angle", reuse_de "Biegewinkel";
        table_length: native_en "Table Length", native_de "Tischlänge", reuse_en "Table Length", reuse_de "Tischlänge";
        shear_sheet: native_en "Shear Sheet", native_de "Blech scheren", reuse_en "Shear Sheet", reuse_de "Blech scheren";
        shear_gap: native_en "Blade Gap", native_de "Schneidspalt", reuse_en "Blade Gap", reuse_de "Schneidspalt";
        blade_length: native_en "Blade Length", native_de "Messerlänge", reuse_en "Blade Length", reuse_de "Messerlänge";
        shear_rating: native_en "Rated Thickness", native_de "Nenndicke", reuse_en "Rated Thickness", reuse_de "Nenndicke";
        blade_rake: native_en "Blade Rake", native_de "Messerneigung", reuse_en "Blade Rake", reuse_de "Messerneigung";
        vibrate_concrete: native_en "Vibrate Concrete", native_de "Beton rütteln", reuse_en "Vibrate Concrete", reuse_de "Beton rütteln";
        needle_radius: native_en "Needle Radius", native_de "Flaschenradius", reuse_en "Needle Radius", reuse_de "Flaschenradius";
        needle_length: native_en "Needle Length", native_de "Flaschenlänge", reuse_en "Needle Length", reuse_de "Flaschenlänge";
        immersion_depth: native_en "Immersion Depth", native_de "Eintauchtiefe", reuse_en "Immersion Depth", reuse_de "Eintauchtiefe";
        action_radius: native_en "Radius of Action", native_de "Wirkungsradius", reuse_en "Radius of Action", reuse_de "Wirkungsradius";
        tool_change: native_en "Tool Change", native_de "Werkzeugwechsel", reuse_en "Tool Change", reuse_de "Werkzeugwechsel";
        rack_tool: native_en "Rack Tool", native_de "Ablagewerkzeug", reuse_en "Rack Tool", reuse_de "Ablagewerkzeug";
        probe_radius: native_en "Probe Radius", native_de "Tastradius", reuse_en "Probe Radius", reuse_de "Tastradius";
        flange_offset: native_en "Flange Offset", native_de "Flanschabstand", reuse_en "Flange Offset", reuse_de "Flanschabstand";
        reach: native_en "Reach", native_de "Reichweite", reuse_en "Reach", reuse_de "Reichweite";
        curing_compound_spray: native_en "Curing Compound Spray", native_de "Nachbehandlungsspray", reuse_en "Curing Compound Spray", reuse_de "Nachbehandlungsspray";
        floor_saw_crosscut: native_en "Floor Saw Crosscut", native_de "Bodensägentrennschnitt", reuse_en "Floor Saw Crosscut", reuse_de "Bodensägentrennschnitt";
        cnc_router_slot: native_en "CNC Router Slot", native_de "CNC-Fräsnut", reuse_en "CNC Router Slot", reuse_de "CNC-Fräsnut";
        rotary_hammer_anchor_bore: native_en "Rotary Hammer Anchor Bore", native_de "Bohrhammer-Dübelloch", reuse_en "Rotary Hammer Anchor Bore", reuse_de "Bohrhammer-Dübelloch";
        wet_cure: native_en "Wet Curing", native_de "Feuchtnachbehandlung", reuse_en "Wet Curing", reuse_de "Feuchtnachbehandlung";
        routed_pass: native_en "Routed Pass", native_de "Fräsbahn", reuse_en "Routed Pass", reuse_de "Fräsbahn";
        route_start: native_en "Start", native_de "Start", reuse_en "Start", reuse_de "Start";
        route_end: native_en "End", native_de "Ende", reuse_en "End", reuse_de "Ende";
        member_placement_invalid: native_en "The blank must have positive dimensions and clear the occupied space.", native_de "Der Rohling braucht positive Abmessungen und freien Platz.", reuse_en "The blank must have positive dimensions and clear the occupied space.", reuse_de "Der Rohling braucht positive Abmessungen und freien Platz.";
        route_invalid: native_en "Invalid route or stock placement.", native_de "Ungültige Fräsbahn oder Rohteilposition.", reuse_en "Invalid route or stock placement.", reuse_de "Ungültige Fräsbahn oder Rohteilposition.";
        route_pick_start: native_en "Pick a start point on the top face", native_de "Startpunkt auf der Oberseite wählen", reuse_en "Pick a start point on the top face", reuse_de "Startpunkt auf der Oberseite wählen";
        route_pick_end: native_en "Pick the end point on the same face", native_de "Endpunkt auf derselben Fläche wählen", reuse_en "Pick the end point on the same face", reuse_de "Endpunkt auf derselben Fläche wählen";
        route_required: native_en "Select two points for the routed pass.", native_de "Zwei Punkte für die Fräsbahn wählen.", reuse_en "Select two points for the routed pass.", reuse_de "Zwei Punkte für die Fräsbahn wählen.";
        cutter_diameter: native_en "Cutter diameter", native_de "Fräserdurchmesser", reuse_en "Cutter diameter", reuse_de "Fräserdurchmesser";
        field_width: native_en "Width", native_de "Breite", reuse_en "Width", reuse_de "Breite";
        field_depth: native_en "Depth", native_de "Tiefe", reuse_en "Depth", reuse_de "Tiefe";
        field_height: native_en "Height", native_de "Höhe", reuse_en "Height", reuse_de "Höhe";
        field_radius: native_en "Radius", native_de "Radius", reuse_en "Radius", reuse_de "Radius";
        field_pos_x: native_en "X", native_de "X", reuse_en "X", reuse_de "X";
        field_pos_y: native_en "Y", native_de "Y", reuse_en "Y", reuse_de "Y";
        field_pos_z: native_en "Z", native_de "Z", reuse_en "Z", reuse_de "Z";
        field_angle: native_en "Angle", native_de "Winkel", reuse_en "Angle", reuse_de "Winkel";
        stock_kind_box: native_en "Box", native_de "Quader", reuse_en "Box", reuse_de "Quader";
        fresh_concrete_stock: native_en "Fresh Concrete", native_de "Frischbeton", reuse_en "Fresh Concrete", reuse_de "Frischbeton";
        mild_steel_sheet: native_en "Mild Steel Sheet", native_de "Baustahlblech", reuse_en "Mild Steel Sheet", reuse_de "Baustahlblech";
        mild_steel_plate: native_en "Mild Steel Plate", native_de "Baustahlplatte", reuse_en "Mild Steel Plate", reuse_de "Baustahlplatte";
        cured_concrete_stock: native_en "Cured Concrete Block", native_de "Ausgehärteter Betonblock", reuse_en "Cured Concrete Block", reuse_de "Ausgehärteter Betonblock";
        requires_mild_steel_plate: native_en "Requires an aligned mild steel plate", native_de "Erfordert eine ausgerichtete Baustahlplatte", reuse_en "Requires an aligned mild steel plate", reuse_de "Erfordert eine ausgerichtete Baustahlplatte";
        requires_cured_concrete_box: native_en "Requires an aligned cured concrete block", native_de "Erfordert einen ausgerichteten ausgehärteten Betonblock", reuse_en "Requires an aligned cured concrete block", reuse_de "Erfordert einen ausgerichteten ausgehärteten Betonblock";
        timber_stock: native_en "Timber Blank", native_de "Holzrohling", reuse_en "Timber Blank", reuse_de "Holzrohling";
        profile_pick_entry: native_en "Choose the entry edge", native_de "Eintrittskante wählen", reuse_en "Choose the entry edge", reuse_de "Eintrittskante wählen";
        profile_pick_exit: native_en "Choose the exit edge", native_de "Austrittskante wählen", reuse_en "Choose the exit edge", reuse_de "Austrittskante wählen";
        profile_invalid: native_en "Choose a stock edge within the rated nozzle travel", native_de "Werkstückkante innerhalb des Düsenfahrwegs wählen", reuse_en "Choose a stock edge within the rated nozzle travel", reuse_de "Werkstückkante innerhalb des Düsenfahrwegs wählen";
        requires_profile_stock: native_en "Requires aligned stock supported by this cutting head", native_de "Erfordert ausgerichtetes Material für diesen Schneidkopf", reuse_en "Requires aligned stock supported by this cutting head", reuse_de "Erfordert ausgerichtetes Material für diesen Schneidkopf";
        requires_timber_stock: native_en "Requires an aligned timber blank", native_de "Erfordert einen ausgerichteten Holzrohling", reuse_en "Requires an aligned timber blank", reuse_de "Erfordert einen ausgerichteten Holzrohling";
        requires_concrete_stock: native_en "Requires concrete stock", native_de "Erfordert ein Betonrohteil", reuse_en "Requires concrete stock", reuse_de "Erfordert ein Betonrohteil";
        requires_fresh_concrete_box: native_en "Requires an aligned box of fresh concrete", native_de "Erfordert einen ausgerichteten Frischbetonquader", reuse_en "Requires an aligned box of fresh concrete", reuse_de "Erfordert einen ausgerichteten Frischbetonquader";
        requires_aligned_box: native_en "Requires aligned rectangular stock", native_de "Erfordert ein ausgerichtetes rechteckiges Rohteil", reuse_en "Requires aligned rectangular stock", reuse_de "Erfordert ein ausgerichtetes rechteckiges Rohteil";
        requires_mild_steel_sheet: native_en "Requires an aligned mild steel sheet", native_de "Erfordert ein ausgerichtetes Baustahlblech", reuse_en "Requires an aligned mild steel sheet", reuse_de "Erfordert ein ausgerichtetes Baustahlblech";
        requires_open_bore: native_en "Choose a matching through-bore", native_de "Passende Durchgangsbohrung wählen", reuse_en "Choose a matching through-bore", reuse_de "Passende Durchgangsbohrung wählen";
        stock_kind_cylinder: native_en "Cylinder", native_de "Zylinder", reuse_en "Cylinder", reuse_de "Zylinder";
        stock_kind_frustum: native_en "Conical Frustum", native_de "Kegelstumpf", reuse_en "Conical Frustum", reuse_de "Kegelstumpf";
        field_bottom_radius: native_en "Bottom Radius", native_de "Unterer Radius", reuse_en "Bottom Radius", reuse_de "Unterer Radius";
        field_top_radius: native_en "Top Radius", native_de "Oberer Radius", reuse_en "Top Radius", reuse_de "Oberer Radius";
        stock_kind_sphere: native_en "Sphere", native_de "Kugel", reuse_en "Sphere", reuse_de "Kugel";
        import_model: native_en "Import Model…", native_de "Modell importieren…", reuse_en "Import Model…", reuse_de "Modell importieren…";
        step_control: native_en "Step", native_de "Schritt", reuse_en "Step", reuse_de "Schritt";
        workshop: native_en "Workshop", native_de "Werkstatt", reuse_en "Workshop", reuse_de "Werkstatt";
        machines: native_en "Machines", native_de "Maschinen", reuse_en "Machines", reuse_de "Maschinen";
        remove_machine: native_en "Remove Machine", native_de "Maschine entfernen", reuse_en "Remove Machine", reuse_de "Maschine entfernen";
        id_field: native_en "ID", native_de "ID", reuse_en "ID", reuse_de "ID";
        kind_field: native_en "Kind", native_de "Art", reuse_en "Kind", reuse_de "Art";
        axis_field: native_en "Axis", native_de "Achse", reuse_en "Axis", reuse_de "Achse";
        machine_field: native_en "Machine", native_de "Maschine", reuse_en "Machine", reuse_de "Maschine";
        place_capability: native_en "Place capability", native_de "Fähigkeit platzieren", reuse_en "Place capability", reuse_de "Fähigkeit platzieren";
        capability_field: native_en "Capability", native_de "Fähigkeit", reuse_en "Capability", reuse_de "Fähigkeit";
        icon_field: native_en "Icon", native_de "Icon", reuse_en "Icon", reuse_de "Icon";
        stock_kind_imported_mesh: native_en "Imported Mesh", native_de "Importiertes Netz", reuse_en "Imported Mesh", reuse_de "Importiertes Netz";
        stock_kind_imported_solid: native_en "Imported Solid", native_de "Importierter Körper", reuse_en "Imported Solid", reuse_de "Importierter Körper";
        stock_kind_reference: native_en "Reference Solid", native_de "Referenzkörper", reuse_en "Reference Solid", reuse_de "Referenzkörper";
        rule_status_ok: native_en "OK", native_de "OK", reuse_en "OK", reuse_de "OK";
        rule_status_error: native_en "Error", native_de "Fehler", reuse_en "Error", reuse_de "Fehler";
        rule_status_pending: native_en "Checked at placement", native_de "Wird beim Platzieren geprüft", reuse_en "Checked at placement", reuse_de "Wird beim Platzieren geprüft";
        rule_needs: native_en "needs", native_de "benötigt", reuse_en "needs", reuse_de "benötigt";
        rule_have: native_en "have", native_de "vorhanden", reuse_en "have", reuse_de "vorhanden";
        duration_field: native_en "Duration", native_de "Dauer", reuse_en "Duration", reuse_de "Dauer";
        tool_field: native_en "Tool", native_de "Werkzeug", reuse_en "Tool", reuse_de "Werkzeug";
        rules_field: native_en "Rules", native_de "Regeln", reuse_en "Rules", reuse_de "Regeln";
        origin_field: native_en "Origin", native_de "Herkunft", reuse_en "Origin", reuse_de "Herkunft";
        range_field: native_en "Range", native_de "Bereich", reuse_en "Range", reuse_de "Bereich";
        step_size_field: native_en "Step size", native_de "Schrittweite", reuse_en "Step size", reuse_de "Schrittweite";
        placement_blocked: native_en "Placement blocked", native_de "Platzierung blockiert", reuse_en "Placement blocked", reuse_de "Platzierung blockiert";
        placement_warning: native_en "Placement allowed with warning", native_de "Platzierung mit Warnung erlaubt", reuse_en "Placement allowed with warning", reuse_de "Platzierung mit Warnung erlaubt";
        unit_count: native_en "count", native_de "Anzahl", reuse_en "count", reuse_de "Anzahl";
        no_valid_stock: native_en "Load a closed solid with valid dimensions.", native_de "Geschlossenen Körper mit gültigen Abmessungen laden.", reuse_en "Load a closed solid with valid dimensions.", reuse_de "Geschlossenen Körper mit gültigen Abmessungen laden.";
        move_earlier: native_en "Move Earlier", native_de "Nach oben", reuse_en "Move Earlier", reuse_de "Nach oben";
        move_later: native_en "Move Later", native_de "Nach unten", reuse_en "Move Later", reuse_de "Nach unten";
        parameters_field: native_en "Parameters", native_de "Parameter", reuse_en "Parameters", reuse_de "Parameter";
        process: native_en "Process", native_de "Prozess", reuse_en "Process", reuse_de "Prozess";
        piece: native_en "Piece", native_de "Teil", reuse_en "Piece", reuse_de "Teil";
        detached: native_en "Missing input", native_de "Fehlende Eingabe", reuse_en "Missing input", reuse_de "Fehlende Eingabe";
        attachment: native_en "Component", native_de "Bauteil", reuse_en "Component", reuse_de "Bauteil";
        state_pending: native_en "pending", native_de "ausstehend", reuse_en "pending", reuse_de "ausstehend";
        state_missing_input: native_en "missing input", native_de "Eingang fehlt", reuse_en "missing input", reuse_de "Eingang fehlt";
        state_failed: native_en "failed", native_de "fehlgeschlagen", reuse_en "failed", reuse_de "fehlgeschlagen";
        state_disabled: native_en "disabled", native_de "deaktiviert", reuse_en "disabled", reuse_de "deaktiviert";
        cut_here: native_en "Cut here", native_de "Hier schneiden", reuse_en "Cut here", reuse_de "Hier schneiden";
        drill_here: native_en "Drill here", native_de "Hier bohren", reuse_en "Drill here", reuse_de "Hier bohren";
        attach_here: native_en "Attach here", native_de "Hier anbauen", reuse_en "Attach here", reuse_de "Hier anbauen";
        isolate: native_en "Isolate", native_de "Isolieren", reuse_en "Isolate", reuse_de "Isolieren";
        show_all: native_en "Show all", native_de "Alle zeigen", reuse_en "Show all", reuse_de "Alle zeigen";
        rename: native_en "Rename", native_de "Umbenennen", reuse_en "Rename", reuse_de "Umbenennen";
        enable: native_en "Enable", native_de "Aktivieren", reuse_en "Enable", reuse_de "Aktivieren";
        disable: native_en "Disable", native_de "Deaktivieren", reuse_en "Disable", reuse_de "Deaktivieren";
        show_state_after: native_en "Show state after this step", native_de "Zustand nach diesem Schritt zeigen", reuse_en "Show state after this step", reuse_de "Zustand nach diesem Schritt zeigen";
        insert_before: native_en "Insert step before", native_de "Schritt davor einfügen", reuse_en "Insert step before", reuse_de "Schritt davor einfügen";
        delete_step: native_en "Delete step", native_de "Schritt löschen", reuse_en "Delete step", reuse_de "Schritt löschen";
        delete_branch: native_en "Delete branch", native_de "Zweig löschen", reuse_en "Delete branch", reuse_de "Zweig löschen";
        delete_attach: native_en "Delete attach step", native_de "Anbauschritt löschen", reuse_en "Delete attach step", reuse_de "Anbauschritt löschen";
    }
}
//#endregion 🔖️Labels

//#region 🔖️Resolvers
/// 🗣️ Resolves the active label set from the OS-owned view context.
pub fn process3d_labels(view_state: &semio_plugin::ViewModel) -> &'static Process3dLabels {
    semio_plugin::resolve_labels::<Process3dLabels>(view_state)
}

/// 🎨️ The icon a process measure renders with, shared by the document panel's step tree and the
/// catalogue's capability listing.
pub fn process3d_measure_icon(measure: &semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure) -> &'static str {
    match measure {
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Cut { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Drill { .. } => "circle-dot",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Attach { .. } => "plus",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CuringCompoundSpray { .. } => "droplets",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::FloorSawCrosscut { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CncRouterSlotRoute { .. } => "cpu",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::RotaryHammerAnchorBore { .. } => "hammer",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WetCure { .. } => "layers",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Countersink { .. } => "circle-dot",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ToolChange { .. } => "wrench",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::VibrateConcrete { .. } => "sparkles",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ShearSheet { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AirBend { .. } => "fold-vertical",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BandSawCurve { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AnnularDrill { .. } => "circle-dot",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ThroughProfile { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlaceMember { .. } => "box",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. } => "combine",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. } => "wrench",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TwistDrill { .. } => "circle-dot",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::MoveMember { .. } => "move",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { .. } => "circle",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HorizontalBandCrosscut { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PocketJigDrill { .. } => "circle-dot",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallSawPanel { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PalletizeLayer { .. } => "component",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ThicknesserPass { .. } | semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::JointerPass { .. } => "layers",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CircularCrosscut { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallChaserTwinKerf { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BiscuitJoinerSlot { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::NailGunContact { .. } => "hammer",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ScrewGunDrive { .. } => "wrench",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HollowChiselMortise { .. } => "circle-dot",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PillarCounterbore { .. } => "circle-dot",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ForstnerBore { .. } => "circle-dot",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondPowerCrosscut { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AngleGrinderParting { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::OrbitalSand { .. } => "circle-dot",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SlidingMiter { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ColdSawCrosscut { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondWireCrosscut { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TableRip { .. } => "scissors",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlungeGroove { .. } => "circle",
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::RoutedPass { .. } => "cpu",
    }
}

/// 🗣️ The localized label a process measure's kind renders with, used by the inspector's step group title.
pub fn process3d_measure_label(measure: &semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure, labels: &Process3dLabels) -> semio_ui_locale::LabelText {
    match measure {
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Cut { .. } => labels.cut,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Drill { .. } => labels.drill,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Attach { .. } => labels.attach,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CuringCompoundSpray { .. } => labels.curing_compound_spray,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::FloorSawCrosscut { .. } => labels.floor_saw_crosscut,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CncRouterSlotRoute { .. } => labels.cnc_router_slot,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::RotaryHammerAnchorBore { .. } => labels.rotary_hammer_anchor_bore,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WetCure { .. } => labels.wet_cure,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Countersink { .. } => labels.countersink,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ToolChange { .. } => labels.tool_change,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::VibrateConcrete { .. } => labels.vibrate_concrete,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ShearSheet { .. } => labels.shear_sheet,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AirBend { .. } => labels.air_bend,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BandSawCurve { .. } => labels.band_saw_curve,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AnnularDrill { .. } => labels.annular_drill,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ThroughProfile { .. } => labels.through_profile,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlaceMember { .. } => labels.place_member,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. } => labels.spot_weld,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. } => labels.blind_rivet,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TwistDrill { .. } => labels.twist_drill,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::MoveMember { .. } => labels.move_member,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { .. } => labels.dado_cut,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HorizontalBandCrosscut { .. } => labels.horizontal_band,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => labels.chain_crosscut,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ThicknesserPass { .. } => labels.thicknesser_pass,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PocketJigDrill { .. } => labels.pocket_jig,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallSawPanel { .. } => labels.wall_saw_pick,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PalletizeLayer { .. } => labels.palletizer,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::JointerPass { .. } => labels.jointer_pass,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CircularCrosscut { .. } => labels.circular_crosscut,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallChaserTwinKerf { .. } => labels.wall_chaser,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BiscuitJoinerSlot { .. } => labels.biscuit_slot,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::NailGunContact { .. } => labels.nail_gun_contact,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ScrewGunDrive { .. } => labels.screw_gun_drive,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HollowChiselMortise { .. } => labels.hollow_chisel_mortise,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PillarCounterbore { .. } => labels.pillar_counterbore,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ForstnerBore { .. } => labels.forstner_bore,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondPowerCrosscut { .. } => labels.diamond_power,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AngleGrinderParting { .. } => labels.angle_grinder_parting,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::OrbitalSand { .. } => labels.orbital_sand,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SlidingMiter { .. } => labels.sliding_miter,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ColdSawCrosscut { .. } => labels.cold_saw_crosscut,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondWireCrosscut { .. } => labels.wire_crosscut,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TableRip { .. } => labels.table_rip,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlungeGroove { .. } => labels.plunge_groove,
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::RoutedPass { .. } => labels.routed_pass,
    }
}
//#endregion 🔖️Resolvers

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
