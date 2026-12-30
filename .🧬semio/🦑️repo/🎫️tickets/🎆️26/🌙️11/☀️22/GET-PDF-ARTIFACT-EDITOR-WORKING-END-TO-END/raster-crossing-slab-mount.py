from pathlib import Path
import re,json
root=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs")
s=p.read_text();old=(root/'🗑️generated/raster-crossing-original.rs').read_text();candidate=(root/'🗑️generated/raster-crossing-sweep.rs').read_text();assert 'const SLAB_ROWS: usize = 128;' in candidate;assert s.count(old)==1;s=s.replace(old,candidate.replace('fn coverage_sweep(','fn coverage(',1))
anchor='    #[test]\n    fn strict_export_rejects_only_visible_strokes_over_the_dash_limit() {';assert s.count(anchor)==1
regression=r"""    #[test]
    fn coverage_slabs_preserve_winding_at_boundaries_and_rectangle_shortcut() {
        let picture = Picture { width: 4, height: 70, pixels: Vec::new() };
        let rectangle = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 66.0), (0.0, 66.0)];
        let analytic = picture.coverage(&[rectangle.clone()], false).unwrap();
        assert!(matches!(analytic.coverage, MaskCoverage::Rectangle(_)));
        let contours = [rectangle.clone(), rectangle];
        let nonzero = picture.coverage(&contours, false).unwrap();
        let even_odd = picture.coverage(&contours, true).unwrap();
        for y in [0, 31, 32, 63, 64, 65] {
            for x in 0..4 {
                assert_eq!(nonzero.at(x, y), 1.0);
                assert_eq!(even_odd.at(x, y), 0.0);
            }
        }
        assert_eq!(nonzero.at(0, 66), 0.0);
    }

"""
s=s.replace(anchor,regression+anchor)
compiled=re.compile(r'(?m)^\s*(?:Checking|Compiling|Finished)\s+')
for name in ['rel46-run.log','rel47-run.log','native-page-panels-post-scope.log']:
 data=(root/'🗑️generated'/name).read_text(errors='replace');assert not compiled.search(data),('compiler started',name)
for ident in ['20261228T173615833Z-74186-t7hpr2','20261228T140811096Z-9267-f1uw70']:
 run=Path('/Users/ueli/Library/Caches/semio/state/3f08bbea/f/runs')/ident;status=json.loads((run/'run.json').read_text());assert status['state']=='running',(ident,status);assert not compiled.search((run/'output.log').read_text(errors='replace')),('compiler started',ident)
print('Rel47/focused native managers running; three logs and manager logs have no compiler markers; mounting slab')
p.write_text(s)
