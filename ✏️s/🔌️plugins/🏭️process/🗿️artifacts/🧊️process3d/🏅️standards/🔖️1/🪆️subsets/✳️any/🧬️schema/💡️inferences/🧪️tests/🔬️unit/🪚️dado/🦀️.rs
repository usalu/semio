use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use super::dado::*;
use semio_framework_3d_brep_engine::Brep;

/// 🧪️ Compares cutter approach and native closed roof and sidewall against the shared dado fixture.
#[test]
fn full_feed_dado_cuts_a_connected_groove_from_the_underside() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/dado.json")).unwrap();
    let bounds: [[f64;3];2] = serde_json::from_value(fixture["stock"].clone()).unwrap();
    let value = |row: &serde_json::Value,key| row[key].as_f64().unwrap();
    let number = |key| value(&fixture["tool"],key);
    let tool = DadoTool { radius:number("radius"), width:number("width"), exposure:number("exposure"),
        remaining_web:number("remainingWeb"), travel:number("travel") };
    for row in fixture["tests"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let pass = DadoPass { feed:serde_json::from_value(row["feed"].clone()).unwrap(), fence:value(row,"fence") };
        let allowed = fixture["expected"]["accepted"].as_array().unwrap().iter().any(|key| key.as_str()==Some(id));
        let result = plan_dado(bounds,row["material"]==fixture["material"],tool,pass,annular_drill_tolerance());
        assert_eq!(result.is_some(),allowed,"{id}");
        let Some(plan) = result else { continue; };
        assert!((plan.approach-value(&fixture["expected"],"bottomHalfChord")).abs()<1e-12);
        assert!(dado_travel_is_clear(plan,tool.radius,[[[0.15,0.09,0.0],[0.2,0.11,0.01]]]));
        assert!(!dado_travel_is_clear(plan,tool.radius,[[[0.15,0.065,0.0],[0.2,0.075,0.01]]]));
        let mut kernel = Brep::new();
        let handle = dado_shape(&mut kernel,bounds,plan).expect("exact native dado");
        let blank: f64 = (0..3).map(|axis| bounds[1][axis]-bounds[0][axis]).product();
        let removed = blank-kernel.volume_sync(&handle).unwrap();
        assert!((removed-value(&fixture["expected"],"removedVolume")).abs()<1e-11);
        let class = |p| format!("{:?}",kernel.classify_point_sync(&handle,p).unwrap());
        for x in [0.05,0.2,0.35] {
            assert_eq!(class([x,pass.fence,0.004]),"Outside");
            assert_eq!(class([x,pass.fence,0.012]),"Inside");
            assert_eq!(class([x,pass.fence+tool.width,0.004]),"Inside");
        }
    }
}
