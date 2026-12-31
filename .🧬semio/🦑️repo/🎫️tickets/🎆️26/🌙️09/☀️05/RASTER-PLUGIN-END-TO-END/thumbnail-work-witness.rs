//! 🧪️ Runs the neutral sparse-thumbnail fixture against the actual Rust thumbnail library.
use semio_framework_ui_row_thumbnail::{SparseThumbnailWork, SIDE};
use std::io::{BufRead, stdin};

fn points(field: &str) -> Vec<(usize, usize, [u8; 4])> {
    field.split_ascii_whitespace().map(|point| {
        let values = point.split(',').map(|value| value.parse::<usize>().unwrap()).collect::<Vec<_>>();
        let [x, y, red, green, blue, alpha] = values.as_slice() else {
            panic!("each point has two coordinates and four channels");
        };
        (*x, *y, [*red as u8, *green as u8, *blue as u8, *alpha as u8])
    }).collect()
}

fn main() {
    let mut cases = 0;
    for line in stdin().lock().lines() {
        let line = line.unwrap();
        let fields = line.split('|').collect::<Vec<_>>();
        let [name, width, height, input, expected] = fields.as_slice() else {
            panic!("each row identifies one sparse thumbnail case");
        };
        let (width, height) = (width.parse::<usize>().unwrap(), height.parse::<usize>().unwrap());
        let mut pixels = vec![0; width * height * 4];
        for (x, y, rgba) in points(input) {
            let at = (y * width + x) * 4;
            pixels[at..at + 4].copy_from_slice(&rgba);
        }
        let expected = points(expected);
        for budget in [1, 17, 4096] {
            let mut work = SparseThumbnailWork::new(pixels.as_slice(), width, height).unwrap();
            assert!(work.take_if(|_| true).is_none());
            while !work.is_complete() {
                let processed = work.advance(budget);
                assert!((1..=budget).contains(&processed), "{name}");
            }
            assert!(work.take_if(|_| false).is_none(), "{name}");
            let completed = work.take_if(|_| true).unwrap();
            assert!(std::ptr::eq(*completed.source(), pixels.as_slice()), "{name}");
            let (source, cells) = completed.into_parts();
            assert!(std::ptr::eq(source, pixels.as_slice()), "{name}");
            let shown = cells.iter().copied().enumerate().filter(|(_, rgba)| rgba[3] != 0)
                .map(|(index, rgba)| (index % SIDE, index / SIDE, rgba)).collect::<Vec<_>>();
            assert_eq!(shown, expected, "{name}");
            assert!(work.take_if(|_| true).is_none(), "{name}");
        }
        let mut cancelled = SparseThumbnailWork::new(pixels.as_slice(), width, height).unwrap();
        assert_eq!(cancelled.advance(0), 0);
        assert!(std::ptr::eq(cancelled.cancel().unwrap(), pixels.as_slice()), "{name}");
        assert!(cancelled.take_if(|_| true).is_none());
        cases += 1;
    }
    assert!(cases > 0);
    println!("{cases} authored sparse cases passed at three turn budgets");
}
