    #[test]
    fn wide_selector_matches_sqlite_and_retires_at_two_work_caps() {
        let doc: DrawingSnapshot = serde_json::from_str(include_str!("ORACLE/document.json")).unwrap();
        let expected: Vec<(usize, u8)> = serde_json::from_str(include_str!("ORACLE/expected.json")).unwrap();
        let assets: Vec<String> = serde_json::from_str(include_str!("ORACLE/assets.json")).unwrap();
        let mut totals = Vec::new();
        for cap in [256, 4096] {
            let pump = OriginalRetirementPump::new();
            let mut turn = pump.turn(4_000_000, u64::MAX, || Some(0), grant()).unwrap();
            let mut compiler = ScopeCompiler::default();
            let mut scratch = ScopeScratch::default();
            let mut roster = SelectedRasterScope::default();
            let mut total = 0;
            let mut maximum = 0;
            let mut complete = false;
            for step in 0..100_000 {
                let ((done, work), _) = turn.with_effect(|effect| {
                    if step % 17 == 0 {
                        let mut denied = effect.nested_within(grant(), 0);
                        let (done, receipt) = compiler.step(&mut scratch, &doc, &mut roster, &mut denied).unwrap();
                        assert!(!done);
                        assert_eq!(receipt, Default::default());
                        assert_eq!(denied.performed_work(), 0, "denied turn {step}");
                    }
                    let mut funded = effect.nested_within(grant(), cap);
                    let (done, receipt) = compiler.step(&mut scratch, &doc, &mut roster, &mut funded).unwrap();
                    assert!(receipt.fits(grant()));
                    (done, funded.performed_work())
                }).unwrap().unwrap();
                assert!(work <= u128::from(cap));
                total += work;
                maximum = maximum.max(work);
                if done {
                    complete = true;
                    break;
                }
            }
            assert!(complete, "never completed at cap {cap}");
            assert_eq!(roster.nodes.len(), expected.len());
            for (ordinal, (end, keep)) in expected.iter().copied().enumerate() {
                let got = roster.node(ordinal).unwrap();
                assert_eq!((got.subtree_end, u8::from(got.keep_trace)), (end, keep), "ordinal {ordinal}");
            }
            let selected = doc.assets.iter().enumerate().filter(|(index, _)| compiler.selects(*index))
                .map(|(_, (key, _))| key.to_string()).collect::<Vec<_>>();
            assert_eq!(selected, assets);
            retire(&mut turn, scratch);
            retire(&mut turn, roster);
            eprintln!("{} oracle nodes, cap {cap}, maximum charged turn {maximum}, total {total} Work", expected.len());
            totals.push(total);
        }
        assert_eq!(totals[0], totals[1]);
    }

    use semio_framework_pixels::PagedRaster;
    use semio_s_artifact_draw_drawing_model::{PathSegment, raster_blob_wire::DrawingRasterBlobReference};
    use std::{cell::Cell, sync::Arc};

    struct FixtureRasterLookup<'a> {
        revision: SnapshotRasterRevision,
        doc: &'a DrawingSnapshot,
        roster: &'a SelectedRasterScope,
        rasters: Vec<Option<Arc<PagedRaster>>>,
        hits: Cell<u8>,
    }

    impl SnapshotRasterLookup for FixtureRasterLookup<'_> {
        fn covers(&self, revision: SnapshotRasterRevision) -> bool {
            revision == self.revision
        }

        fn scoped_raster_node(&self, revision: SnapshotRasterRevision, ordinal: usize) -> Option<ScopedRasterNode> {
            self.covers(revision).then(|| self.roster.node(ordinal)).flatten()
        }

        fn raster(&self, revision: SnapshotRasterRevision, index: usize, reference: &DrawingRasterBlobReference) -> Option<&Arc<PagedRaster>> {
            let (_, asset) = self.doc.asset_at(index)?;
            if !self.covers(revision) || asset.blob.as_ref()? != reference {
                return None;
            }
            let raster = self.rasters.get(index)?.as_ref()?;
            self.hits.set(self.hits.get() | (1 << index));
            Some(raster)
        }
    }

    #[test]
    fn scoped_blob_trace_and_image_feed_the_actual_vector_job() {
        use semio_s_artifact_draw_drawing_scene::{booleans::DocumentBooleanLimits, trace::DocumentTraceLimits};

        let inline = fixture();
        let mut document = serde_json::to_value(&inline).unwrap();
        let medium = std::env::var_os("DRAW_JOINT_SVG_MEDIUM").is_some();
        if medium {
            let layers = document["layers"].as_array_mut().unwrap();
            let image = layers.iter_mut().find(|layer| layer["id"] == "visible-image").unwrap();
            image["transform"] = json!({"x":0,"y":0,"scaleX":1,"scaleY":1,"shear":0,"rotation":0});
            image["width"] = json!(384);
            image["height"] = json!(384);
            let result = layers.iter_mut().find(|layer| layer["id"] == "result").unwrap();
            result["transform"]["x"] = json!(400);
            result["transform"]["y"] = json!(400);
        }
        for (index, (key, asset)) in document["assets"].as_object_mut().unwrap().iter_mut().enumerate() {
            let (width, height) = if medium && key == "paint" { (384, 384) } else {
                (asset["width"].as_u64().unwrap(), asset["height"].as_u64().unwrap())
            };
            let bytes = width * height * 4;
            *asset = json!({"width":width,"height":height,"samples":[],"blob":{
                "width":width,"height":height,"format":"rgba8","blob":{
                    "version":1,"root":format!("{:064x}",index+1),"size":bytes,"pages":bytes.div_ceil(65_480)
                }
            }});
        }
        let doc: DrawingSnapshot = serde_json::from_value(document).unwrap();
        assert!(doc.assets.iter().all(|(_, asset)| asset.valid_storage()));
        let pump = OriginalRetirementPump::new();
        let mut turn = pump.turn(1_000_000, u64::MAX, || Some(0), grant()).unwrap();
        let mut compiler = ScopeCompiler::default();
        let mut scratch = ScopeScratch::default();
        let mut roster = SelectedRasterScope::default();
        let mut selected = false;
        for _ in 0..10_000 {
            let (result, _) = turn.with_effect(|effect| compiler.step(&mut scratch, &doc, &mut roster, effect)).unwrap().unwrap();
            if result.unwrap().0 {
                selected = true;
                break;
            }
        }
        assert!(selected);
        let revision = SnapshotRasterRevision { issuer: 17, generation: 1, canonical: [31;32], base: None };
        let lookup = FixtureRasterLookup {
            revision,
            doc: &doc,
            roster: &roster,
            rasters: doc.assets.iter().enumerate().map(|(index, (key, asset))| {
                if !compiler.selects(index) {
                    return None;
                }
                if medium && key.to_string() == "paint" {
                    let samples = (0..asset.height).flat_map(|y| (0..asset.width)
                        .map(move |x| [x as u8,y as u8,(x^y) as u8,255]));
                    return Some(Arc::new(PagedRaster {
                        width: asset.width, height: asset.height, samples: PagedList::try_from_iter(samples).unwrap(),
                    }));
                }
                let source = inline.asset(&key.to_string()).unwrap();
                Some(Arc::new(PagedRaster { width: source.width, height: source.height, samples: source.samples.clone() }))
            }).collect(),
            hits: Cell::new(0),
        };
        let foreign = SnapshotRasterRevision { generation: 2, ..revision };
        assert!(lookup.scoped_raster_node(foreign, 0).is_none());
        for (index, (_, asset)) in doc.assets.iter().enumerate() {
            assert!(lookup.raster(foreign, index, asset.blob.as_ref().unwrap()).is_none());
        }
        let limits = DocumentSceneLimits {
            max_nodes: 32, max_depth: 16, max_segments: 65536, max_references: 256, max_source_bytes: 1_000_000,
        };
        let algorithms = DocumentAlgorithmLimits {
            max_work: 10_000_000,
            trace: DocumentTraceLimits {
                max_pixels: 100000, max_admitted_pixels: 100000, max_source_bytes: 100000,
                max_edges: 65536, max_segments: 65536, max_retained_segments: 65536, max_work: 10_000_000,
            },
            booleans: DocumentBooleanLimits {
                tolerance: 0.005, epsilon: 1e-8, max_depth: 32, max_references: 256, max_edges: 65536,
                max_parameters: 262144, max_atomic_edges: 65536, max_segments: 65536,
                max_retained_segments: 262144, max_work: 10_000_000,
            },
        };
        let rows: Vec<Value> = serde_json::from_str(include_str!("FIXTURE")).unwrap();
        let oracle = &rows.iter().find(|row| row["name"] == "actual traced geometry is a Boolean operand")
            .unwrap()["expectedGeometry"];
        let caps: &[usize] = if medium { &[512, 4096] } else { &[1, 7, 4096] };
        for &cap in caps {
            let mut funds = wallet();
            let mut job = DocumentVectorJob::new(&doc, limits, algorithms).unwrap();
            let mut completed = false;
            for _ in 0..100_000 {
                assert!(matches!(job.result(), Err(DocumentSceneError::Incomplete)));
                if funds.turn_effect(cap, |ledger, effect| job.advance_with_rasters(&lookup, revision, cap, ledger, effect)).unwrap().done {
                    completed = true;
                    break;
                }
            }
            assert!(completed);
            let (owner, output) = job.into_retirement();
            let plan = output.unwrap();
            assert_eq!(plan.assets.iter().map(|asset| asset.id.as_str()).collect::<Vec<_>>(), ["paint", "source"]);
            for asset in &plan.assets {
                let index = doc.assets.iter().position(|(key, _)| key.to_string() == asset.id).unwrap();
                assert!(Arc::ptr_eq(&asset.image, lookup.rasters[index].as_ref().unwrap()));
            }
            assert!(plan.nodes.iter().any(|node| node.id == "traced" && !node.visible));
            assert!(plan.nodes.iter().any(|node| node.id == "visible-image" && node.visible));
            assert!(!plan.nodes.iter().any(|node| node.id == "unrelated" || node.id == "hidden-image"));
            let result = plan.nodes.iter().find(|node| node.id == oracle["id"].as_str().unwrap()).unwrap();
            let DocumentSceneContent::Path { segments, .. } = &result.content else {
                panic!("Boolean result must resolve to a path");
            };
            let (mut start, mut previous, mut sum, mut contours) = ([0.0; 2], [0.0; 2], 0.0, 0);
            for segment in segments {
                let next = match *segment {
                    PathSegment::Move { to } => {
                        contours += 1;
                        start = to;
                        previous = to;
                        continue;
                    }
                    PathSegment::Line { to } => to,
                    PathSegment::Close => start,
                    _ => panic!("Boolean result must contain line segments"),
                };
                sum += previous[0] * next[1] - previous[1] * next[0];
                previous = next;
            }
            let area = sum.abs() / 2.0;
            assert!((area - oracle["area"].as_f64().unwrap()).abs() < 1e-8);
            assert_eq!(contours, oracle["contours"].as_u64().unwrap());
            close_vector_owner(owner, &mut funds);
            funds.close_owned(plan);
            eprintln!("vector cap {cap}, Boolean area {area}, contours {contours}");
        }
        cancel_scoped_vector(&doc, &lookup, limits, algorithms);
        let hits = doc.assets.iter().enumerate().filter(|(index, _)| lookup.hits.get() & (1 << index) != 0)
            .map(|(_, (key, _))| key.to_string()).collect::<Vec<_>>();
        assert_eq!(hits, ["paint", "source"]);
        let mut funds = wallet();
        for raster in lookup.rasters.into_iter().flatten() {
            funds.close_owned(Arc::try_unwrap(raster).ok().expect("only the fixture raster owner remains"));
        }
        retire(&mut turn, scratch);
        retire(&mut turn, roster);
    }

    fn cancel_scoped_vector(
        doc: &DrawingSnapshot,
        lookup: &FixtureRasterLookup<'_>,
        limits: DocumentSceneLimits,
        algorithms: DocumentAlgorithmLimits,
    ) {
        for phase in ["preparing", "tracing", "algorithms"] {
            let mut funds = wallet();
            let mut job = DocumentVectorJob::new(doc, limits, algorithms).unwrap();
            let mut reached = false;
            for _ in 0..100_000 {
                let progress = funds.turn_effect(1, |ledger, effect| {
                    job.advance_with_rasters(lookup, lookup.revision, 1, ledger, effect)
                }).unwrap();
                if progress.phase == phase {
                    reached = true;
                    break;
                }
                assert!(!progress.done);
            }
            assert!(reached, "never reached {phase}");
            job.cancel();
            assert!(matches!(job.result(), Err(DocumentSceneError::Cancelled)));
            let (owner, output) = job.into_retirement();
            assert!(output.is_none());
            close_vector_owner(owner, &mut funds);
        }
    }

    fn close_vector_owner(mut owner: DocumentVectorRetirement<'_>, funds: &mut funding::Wallet) {
        for _ in 0..2_000_000 {
            if owner.terminal_is_empty() {
                break;
            }
            let body = funds.remaining().maximum_copy_bytes;
            let demand = owner.next_demand(body).unwrap();
            let progress = funds.close_turn(demand, |effect| owner.close_step(body, effect)).unwrap().progress();
            assert_ne!(progress, Default::default());
        }
        assert!(owner.terminal_is_empty());
    }

