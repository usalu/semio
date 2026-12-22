mod adapter {
    type ClipMatrix = [[f64;4];4];
    fn transform_clip_coordinates(matrix: ClipMatrix, xyz: [f64;4]) -> [f64;4] {
        std::array::from_fn(|row| (0..4).map(|column| matrix[column][row] * xyz[column]).sum())
    }
    #[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/🧊️brep-lines/🦀️.rs"]
    mod subject;
    #[cfg(test)] mod tests {
        use super::{subject::{BrepLinework,BrepStep},ClipMatrix};
        fn identity() -> ClipMatrix { [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]] }
        #[test] fn line_reaches_real_adapter_with_axis_conversion() {
            let json = br#"{"version":1,"edges":[{"id":"e","curve":{"kind":"line","origin":[0,0,0],"direction":[1,2,3],"range":[0,1]}}]}"#;
            let mut work=BrepLinework::new(json).unwrap(); assert_eq!(work.len(),1);
            match work.step(identity(),identity(),(100,100)).unwrap() { BrepStep::Segment(points) => assert_eq!(points,[[0.0,0.0,0.0,1.0],[1.0,-3.0,2.0,1.0]]), _ => panic!("expected segment") };
            assert!(matches!(work.step(identity(),identity(),(100,100)).unwrap(), BrepStep::FinishedEdge));
            assert!(matches!(work.step(identity(),identity(),(100,100)).unwrap(), BrepStep::Complete));
            assert!(work.close_step());
        }
        #[test] fn curve_and_invalid_payload() {
            let json=br#"{"version":1,"edges":[{"id":"c","curve":{"kind":"ellipse","center":[0,0,0],"majorAxis":[0.5,0,0],"minorAxis":[0,0,0.5],"range":[0,3.141592653589793]}}]}"#;
            let mut work=BrepLinework::new(json).unwrap(); let mut segments=0;
            for _ in 0..1000 { match work.step(identity(),identity(),(100,100)).unwrap() { BrepStep::Segment(_) => segments+=1, BrepStep::Complete => break, _ => {} } }
            assert!(segments>2); assert!(BrepLinework::new(br#"{"version":1,"edges":[{"id":"bad"}]}"#).is_err());
        }
        #[test] fn authored_line_is_split_by_shared_visibility_kernel() {
            use semio_renderer_projected_linework::visibility::{Occluders,LineStep};
            let json=br#"{"version":1,"edges":[{"id":"e","curve":{"kind":"line","origin":[-0.8,0.6,0],"direction":[1.6,0,0],"range":[0,1]}}]}"#;
            let mut work=BrepLinework::new(json).unwrap();
            let BrepStep::Segment(clip)=work.step(identity(),identity(),(100,100)).unwrap() else { panic!("expected authored edge") };
            let projected=clip.map(|p| [p[0]/p[3]*50.0,-p[1]/p[3]*50.0,p[2]/p[3]]);
            let mut occluders=Occluders::new((100,100));
            occluders.insert_precise([[-10.0,-10.0,0.1],[10.0,-10.0,0.1],[0.0,10.0,0.1]]);
            let mut line=occluders.line_precise(projected); let mut result=Vec::new();
            loop { match line.next(&occluders) { LineStep::Pending => {}, LineStep::Segment {points,hidden} => result.push((points,hidden)), LineStep::Complete => break } }
            assert_eq!(result.len(),3); assert_eq!(result.iter().map(|(_,h)|*h).collect::<Vec<_>>(),[false,true,false]);
            for (actual,expected) in [result[0].0[0][0],result[0].0[1][0],result[1].0[1][0],result[2].0[1][0]].into_iter().zip([-40.0,-5.0,5.0,40.0]) { assert!((actual-expected).abs()<1e-4); }
        }
    }
}
