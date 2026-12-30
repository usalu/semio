// 🧩 Atomic export transaction for an admitted graph.
fn contains_name(value:&Value,name:&str)->bool {
    match value {
        Value::String(text)=>text.eq_ignore_ascii_case(name),
        Value::Array(values)=>values.iter().any(|value|contains_name(value,name)),
        Value::Object(object)=>object.iter().any(|(key,value)|key.eq_ignore_ascii_case(name)||contains_name(value,name)),
        _=>false,
    }
}
fn ascii_values(value:&Value)->bool {
    match value {
        Value::String(text)=>text.is_ascii(),
        Value::Array(values)=>values.iter().all(ascii_values),
        Value::Object(object)=>object.iter().all(|(key,value)|key.is_ascii()&&ascii_values(value)),
        _=>true,
    }
}
pub(super) fn write_cav(document:&mut Object,model:&Model)->Result<(), &'static str> {
    let admitted=admit_cav(model)?;
    let plan=admitted.plan();
    let mut rows=cav_reference_objects(&plan)?;
    rows.push(("Schedule:Constant",admitted.always_on_schedule_name.clone(),Value::Object(Object::from_iter([field("schedule_type_limits_name",SCHEDULE_LIMITS_ANY),field("hourly_value",1.0)]))));
    let existing=Value::Object(document.clone());
    if !ascii_values(&existing) { return Err("cav.non-ascii-namespace"); }
    let schedule=existing.get("Schedule:Constant").and_then(|v|v.get(&admitted.setpoint_schedule_name)).ok_or("cav.schedule-owner")?;
    if schedule.get("hourly_value").and_then(Value::as_f64)!=Some(admitted.constant_supply_temperature_c) || schedule.get("schedule_type_limits_name").and_then(Value::as_str)!=Some(SCHEDULE_LIMITS_ANY) { return Err("cav.schedule-owner"); }
    if let Some(connections)=existing.get("ZoneHVAC:EquipmentConnections") {
        if connections.as_object().ok_or("cav.connections")?.iter().any(|(_,row)|row.get("zone_name").and_then(Value::as_str).is_some_and(|zone|zone.eq_ignore_ascii_case(&admitted.zone_name))) { return Err("cav.zone-owned"); }
    }
    let nodes=["Supply Inlet","Coil Outlet","Fan Outlet","Demand Inlet","Demand Outlet","Terminal Inlet","Zone Inlet","Zone Air","Zone Return"];
    for suffix in nodes {if contains_name(&existing,&format!("{} {suffix}",admitted.prefix)){return Err("cav.node-collision");}}
    let mut names=Vec::<String>::new();
    for (kind,name,_) in &rows {
        if name.is_empty() || !name.is_ascii() || names.iter().any(|other|other.eq_ignore_ascii_case(name)) { return Err("cav.name-collision"); }
        if !(*kind=="Schedule:Constant" && name.as_str()==admitted.setpoint_schedule_name.as_str()) && contains_name(&existing,name) { return Err("cav.name-collision"); }
        names.push(name.clone());
    }
    let mut next=document.clone();let mut schedules=0;let mut connections=0;
    for (kind,name,row) in rows {
        if kind=="ZoneHVAC:EquipmentConnections" { if row.get("zone_name").and_then(Value::as_str)!=Some(admitted.zone_name.as_str()){return Err("cav.zone-owned");} connections+=1; }
        if !next.contains_key(kind) { next.insert(kind,Value::Object(Object::new())); }
        let group=next.get_mut(kind).and_then(Value::as_object_mut).ok_or("cav.object")?;
        if kind=="Schedule:Constant" && name==admitted.setpoint_schedule_name { schedules+=1; if row.get("hourly_value").and_then(Value::as_f64)!=Some(admitted.constant_supply_temperature_c){return Err("cav.schedule-owner");} }
        else if group.iter().any(|(key,_)|key.eq_ignore_ascii_case(&name)){return Err("cav.name-collision");}
        group.insert(name,row);
    }
    if schedules!=1 || connections!=1 {return Err("cav.incomplete");}
    *document=next;Ok(())
}
