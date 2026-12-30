#[test]
fn withheld_turn_and_cancellation_do_not_emit_or_advance() {
    let ring = [[1.5, -1., 0.], [2.5, -1., 0.], [2.5, 1., 0.], [1.5, 1., 0.]];
    let caps = [[0, 1, 2], [0, 2, 3]];
    let mut sweep = Sweep::new(&ring, &caps, [0., 0., 0.], [0., 1., 0.], std::f64::consts::FRAC_PI_2, 3).unwrap();
    let before = sweep.position();
    assert_eq!(sweep.turn(&ring, &caps, false, false), Turn::Pending);
    assert_eq!(sweep.position(), before);
    assert_eq!(sweep.turn(&ring, &caps, true, true), Turn::Cancelled);
    assert_eq!(sweep.turn(&ring, &caps, true, false), Turn::Cancelled);
}

#[test]
fn admitted_quarter_turn_produces_closed_oriented_mesh_and_caps() {
    let ring = [[1.5, -1., 0.], [2.5, -1., 0.], [2.5, 1., 0.], [1.5, 1., 0.]];
    let caps = [[0, 1, 2], [0, 2, 3]];
    let mut sweep = Sweep::new(&ring, &caps, [0., 0., 0.], [0., 1., 0.], std::f64::consts::FRAC_PI_2, 3).unwrap();
    let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
    loop { match sweep.turn(&ring, &caps, true, false) { Turn::Vertex(p) => vertices.push(p), Turn::Triangle(t) => triangles.push(t), Turn::Done => break, Turn::Pending => (), other => panic!("{other:?}") } }
    assert_eq!((vertices.len(), triangles.len()), (16, 28));
    let mut edges = std::collections::BTreeMap::new();
    let mut volume = 0.;
    for [a,b,c] in triangles { for (u,v) in [(a,b),(b,c),(c,a)] { let entry=edges.entry((u.min(v),u.max(v))).or_insert((0,0)); entry.0+=1;entry.1+=if u<v{1}else{-1}; } let [x,y,z] = [vertices[a as usize],vertices[b as usize],vertices[c as usize]]; volume += dot(x,cross(y,z))/6.; }
    assert!(edges.values().all(|edge| *edge == (2,0)));
    assert!((volume-6.).abs()<1e-10, "{volume}");
}

#[test]
fn axis_crossing_full_turn_and_invalid_inputs_refuse() {
    let caps = [[0,1,2],[0,2,3]];
    let ring = [[-1.,-1.,0.],[1.,-1.,0.],[1.,1.,0.],[-1.,1.,0.]];
    for (axis, angle, count) in [([0.,1.,0.],1.,3),([0.,0.,0.],1.,3),([0.,1.,0.],std::f64::consts::TAU,3),([0.,1.,0.],1.,0)] {
        match Sweep::new(&ring,&caps,[0.,0.,0.],axis,angle,count) { Err(_) => (), Ok(mut s) => { let mut outcome=Turn::Pending; for _ in 0..16 { outcome=s.turn(&ring,&caps,true,false); if !matches!(outcome,Turn::Pending) {break} } assert!(matches!(outcome,Turn::Refused(_))); } }
    }
}

#[test]
fn preview_does_not_consume_a_turn_until_the_caller_commits() {
    let ring=[[1.5,-1.,0.],[2.5,-1.,0.],[2.5,1.,0.],[1.5,1.,0.]];
    let caps=[[0,1,2],[0,2,3]];
    let mut sweep=Sweep::new(&ring,&caps,[0.,0.,0.],[0.,1.,0.],std::f64::consts::FRAC_PI_2,3).unwrap();
    let before=sweep.position();
    let (a,next)=sweep.preview(&ring,&caps,false);
    let (b,again)=sweep.preview(&ring,&caps,false);
    assert_eq!(a,b);assert_eq!(sweep.position(),before);assert_eq!(next.position(),again.position());
    sweep=next;assert_ne!(sweep.position(),before);
}
