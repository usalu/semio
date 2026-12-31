#[test]
fn mixed_opening_cutouts_preserve_window_and_assign_door_shadow() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("door-thermal-mixed.fixture.json")).unwrap();
 fn ring(v:&serde_json::Value)->Vec<[f64;3]>{v.as_array().unwrap().iter().map(|p|[p[0].as_f64().unwrap(),p[1].as_f64().unwrap(),p[2].as_f64().unwrap()]).collect()}
 fn vector(v:&serde_json::Value)->[f64;3]{[v[0].as_f64().unwrap(),v[1].as_f64().unwrap(),v[2].as_f64().unwrap()]}
 fn near(actual:f64,expected:f64){assert!((actual-expected).abs()<1e-9,"actual {actual}, expected {expected}")}
 let host=ring(&fixture["host"]);let window=ring(&fixture["window"]["polygon"]);let door=ring(&fixture["door"]["polygon"]);let caster=ring(&fixture["caster"]);
 let normal=vector(&fixture["normal"]);let sun=vector(&fixture["sun"]);let expected=&fixture["expected"];
 let gross=geometry::surface_area_m2(&host);let window_area=geometry::surface_area_m2(&window);let door_area=geometry::surface_area_m2(&door);
 near(gross,expected["grossM2"].as_f64().unwrap());near(window_area,expected["windowM2"].as_f64().unwrap());near(door_area,expected["doorM2"].as_f64().unwrap());
 near(gross-window_area,expected["windowOnlyNetM2"].as_f64().unwrap());near(gross-window_area-door_area,expected["mixedNetM2"].as_f64().unwrap());
 let window_only=sunlit_fraction(&host,normal,std::iter::once(window.as_slice()),std::iter::once(caster.as_slice()),sun);
 let mixed=sunlit_fraction(&host,normal,[window.as_slice(),door.as_slice()].into_iter(),std::iter::once(caster.as_slice()),sun);
 let window_lit=sunlit_fraction(&window,normal,std::iter::empty(),std::iter::once(caster.as_slice()),sun);
 let door_lit=sunlit_fraction(&door,normal,std::iter::empty(),std::iter::once(caster.as_slice()),sun);
 near(window_only,expected["windowOnlyHostSunlit"].as_f64().unwrap());near(mixed,expected["mixedHostSunlit"].as_f64().unwrap());near(window_lit,expected["windowSunlit"].as_f64().unwrap());near(door_lit,expected["doorSunlit"].as_f64().unwrap());
}
