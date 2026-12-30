#[derive(Clone, Copy)]
struct CoverageEdge { first: usize, end: usize, x0:f64, y0:f64, x1:f64, y1:f64, winding:i32 }

#[derive(Default)]
struct CoverageRow {
    spans: [Vec<(f64,f64)>; SUBROWS],
}

impl CoverageRow {
    fn at(&self, column: usize) -> f64 {
        let start = column as f64;
        let end = start+1.0;
        let mut covered = 0.0;
        for spans in &self.spans {
            let at = spans.partition_point(|&(_,to)| to<=start);
            for &(from,to) in &spans[at..] {
                if from>=end { break; }
                covered += (to.min(end)-from.max(start)).max(0.0)/SUBROWS as f64;
            }
        }
        covered
    }

    fn resident_bytes(&self) -> usize { self.spans.iter().map(|spans|spans.capacity()*size_of::<(f64,f64)>()).sum() }
}

struct PolygonRows {
    edges: Vec<CoverageEdge>,
    active: Vec<usize>,
    crossings: Vec<(f64,i32)>,
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    next_edge: usize,
    next_row: usize,
    even_odd: bool,
}

impl PolygonRows {
    fn new(left:usize, top:usize, width:usize, height:usize, contours:&[Contour], even_odd:bool) -> Result<Self, PageRasterError> {
        let rows = height.checked_mul(SUBROWS).ok_or(PageRasterError::Capacity)?;
        let row_of = |y:f64| ((y-top as f64)*SUBROWS as f64-0.5).ceil().clamp(0.0,rows as f64) as usize;
        let mut edges = Vec::new();
        for contour in contours {
            for index in 0..contour.len() {
                let ((x0,y0),(x1,y1)) = (contour[index], contour[(index+1)%contour.len()]);
                if y0 == y1 { continue; }
                let (upper,lower,winding)=if y0<y1 {(y0,y1,1)}else{(y1,y0,-1)};
                let (first,end)=(row_of(upper),row_of(lower));
                if first>=end { continue; }
                edges.try_reserve(1).map_err(|_|PageRasterError::Capacity)?;
                edges.push(CoverageEdge{first,end,x0,y0,x1,y1,winding});
            }
        }
        edges.sort_unstable_by_key(|edge|edge.first);
        Ok(Self{edges,active:Vec::new(),crossings:Vec::new(),left,top,width,height,next_edge:0,next_row:0,even_odd})
    }

    fn next_row(&mut self, output: &mut CoverageRow) -> Result<bool,PageRasterError> {
        if self.next_row==self.height { return Ok(false); }
        for (sample,spans) in output.spans.iter_mut().enumerate() {
            let row = self.next_row*SUBROWS + sample;
            self.active.retain(|&index|self.edges[index].end>row);
            while let Some(edge)=self.edges.get(self.next_edge).filter(|edge|edge.first==row) {
                if edge.end>row {
                    self.active.try_reserve(1).map_err(|_|PageRasterError::Capacity)?;
                    self.active.push(self.next_edge);
                }
                self.next_edge+=1;
            }
            self.crossings.clear();
            self.crossings.try_reserve(self.active.len()).map_err(|_|PageRasterError::Capacity)?;
            let y = self.top as f64 + (row as f64+0.5)/SUBROWS as f64;
            for &index in &self.active {
                let CoverageEdge{x0,y0,x1,y1,winding,..}=self.edges[index];
                self.crossings.push((x0+(y-y0)/(y1-y0)*(x1-x0)-self.left as f64,winding));
            }
            self.crossings.sort_unstable_by(|a,b|a.0.total_cmp(&b.0));
            spans.clear();
            let mut winding=0;
            for pair in self.crossings.windows(2) {
                winding+=pair[0].1;
                if if self.even_odd {winding%2==0}else{winding==0} { continue; }
                let (from,to)=(pair[0].0.clamp(0.0,self.width as f64),pair[1].0.clamp(0.0,self.width as f64));
                if !(to>from) { continue; }
                spans.try_reserve(1).map_err(|_|PageRasterError::Capacity)?;
                spans.push((from,to));
            }
        }
        self.next_row+=1;
        Ok(true)
    }

    fn resident_bytes(&self) -> usize {
        self.edges.capacity()*size_of::<CoverageEdge>() + self.active.capacity()*size_of::<usize>() +
        self.crossings.capacity()*size_of::<(f64,i32)>()
    }
}
