# 📏 Label audit: single-family houses

Scales 1:50 and 1:100. Paper size = `sizeMm` (identical at both scales, so already paper mm). Model size in m = `sizeMm` x scale / 1000. Text box: width = 0.5 x size x characters, height = size, anchored by `anchor` (start/middle/end) at (x, y), vertically centred on y, rotated by `rotationDeg` about the anchor.

Data notes: text shapes carry no size in metres (only `sizeMm`); no `dimension` shapes exist in any floor-plan geometry (only path, poly, text), so dimension keys could not be printed. Room titles are matched to layout rooms by EN or DE text on the storey's floor plan.

## Summary per house and scale

| house | scale | rooms | title missing | anchor outside room | box outside room | box overlaps fixture | paper < 1.8 mm |
|---|---|---|---|---|---|---|---|
| corner-football-house | 1:50 | 29 | 0 | 0 | 0 | 0 | 0 |
| corner-football-house | 1:100 | 29 | 0 | 0 | 0 | 0 | 0 |
| courtyard-pool-house | 1:50 | 20 | 0 | 0 | 0 | 0 | 0 |
| courtyard-pool-house | 1:100 | 20 | 0 | 0 | 0 | 0 | 0 |
| garden-veranda-house | 1:50 | 15 | 0 | 0 | 0 | 0 | 0 |
| garden-veranda-house | 1:100 | 15 | 0 | 0 | 0 | 0 | 0 |
| hillside-badminton-house | 1:50 | 30 | 0 | 0 | 0 | 0 | 0 |
| hillside-badminton-house | 1:100 | 30 | 0 | 0 | 0 | 0 | 0 |
| slope-cantilever-house | 1:50 | 18 | 0 | 0 | 0 | 0 | 0 |
| slope-cantilever-house | 1:100 | 18 | 0 | 0 | 0 | 0 | 0 |
| stacked-box-house | 1:50 | 21 | 0 | 0 | 0 | 0 | 0 |
| stacked-box-house | 1:100 | 21 | 0 | 0 | 0 | 0 | 0 |
| street-court-house | 1:50 | 32 | 0 | 0 | 0 | 0 | 0 |
| street-court-house | 1:100 | 32 | 0 | 0 | 0 | 0 | 0 |
| twin-cantilever-house | 1:50 | 20 | 0 | 0 | 0 | 0 | 0 |
| twin-cantilever-house | 1:100 | 20 | 0 | 0 | 0 | 1 | 0 |

## Room titles and areas at 1:50 and 1:100

| house | storey | room | title 1:50 | title 1:100 | area text 1:50 | area text 1:100 | same title | same area |
|---|---|---|---|---|---|---|---|---|
| corner-football-house | ground-floor | kitchen | Kitchen | Kitchen | 18.4 m² | 18.4 m² | yes | yes |
| corner-football-house | ground-floor | dining | Dining | Dining | 31.1 m² | 31.1 m² | yes | yes |
| corner-football-house | ground-floor | living | Living | Living | 32.3 m² | 32.3 m² | yes | yes |
| corner-football-house | ground-floor | hall | Entrance hall | Entrance hall | 17.0 m² | 17.0 m² | yes | yes |
| corner-football-house | ground-floor | corridor | Corridor | Corridor | 14.2 m² | 14.2 m² | yes | yes |
| corner-football-house | ground-floor | cloakroom | Cloakroom | Cloakroom | 3.0 m² | 3.0 m² | yes | yes |
| corner-football-house | ground-floor | wc | WC | WC | 3.3 m² | 3.3 m² | yes | yes |
| corner-football-house | ground-floor | office | Office | Office | 10.1 m² | 10.1 m² | yes | yes |
| corner-football-house | ground-floor | technical | Plant room | Plant room | 9.7 m² | 9.7 m² | yes | yes |
| corner-football-house | ground-floor | guest | Guest room | Guest room | 15.5 m² | 15.5 m² | yes | yes |
| corner-football-house | ground-floor | shower | Shower room | Shower room | 8.4 m² | 8.4 m² | yes | yes |
| corner-football-house | ground-floor | pantry | Pantry | Pantry | 2.9 m² | 2.9 m² | yes | yes |
| corner-football-house | upper-floor | loggia-east | Loggia | Loggia | 27.4 m² | 27.4 m² | yes | yes |
| corner-football-house | upper-floor | child-1 | Child's room 1 | Child's room 1 | 20.9 m² | 20.9 m² | yes | yes |
| corner-football-house | upper-floor | child-2 | Child's room 2 | Child's room 2 | 20.9 m² | 20.9 m² | yes | yes |
| corner-football-house | upper-floor | child-3 | Child's room 3 | Child's room 3 | 20.9 m² | 20.9 m² | yes | yes |
| corner-football-house | upper-floor | corridor-upper | Corridor | Corridor | 14.6 m² | 14.6 m² | yes | yes |
| corner-football-house | upper-floor | linen | Linen | Linen | 2.5 m² | 2.5 m² | yes | yes |
| corner-football-house | upper-floor | bath | Bathroom | Bathroom | 13.3 m² | 13.3 m² | yes | yes |
| corner-football-house | upper-floor | laundry | Laundry | Laundry | 9.7 m² | 9.7 m² | yes | yes |
| corner-football-house | upper-floor | wc-upper | WC | WC | 2.4 m² | 2.4 m² | yes | yes |
| corner-football-house | upper-floor | lobby-upper | Lobby | Lobby | 2.4 m² | 2.4 m² | yes | yes |
| corner-football-house | upper-floor | play | Playroom | Playroom | 23.1 m² | 23.1 m² | yes | yes |
| corner-football-house | upper-floor | gallery | Gallery | Gallery | 21.8 m² | 21.8 m² | yes | yes |
| corner-football-house | upper-floor | terrace | Terrace | Terrace | 53.7 m² | 53.7 m² | yes | yes |
| corner-football-house | upper-floor | master | Master bedroom | Master bedroom | 35.1 m² | 35.1 m² | yes | yes |
| corner-football-house | upper-floor | dressing | Dressing room | Dressing room | 9.7 m² | 9.7 m² | yes | yes |
| corner-football-house | upper-floor | master-bath | Master bath | Master bath | 10.8 m² | 10.8 m² | yes | yes |
| corner-football-house | upper-floor | loggia-master | Loggia | Loggia | 21.9 m² | 21.9 m² | yes | yes |
| courtyard-pool-house | cellar | cellar-corridor | Cellar corridor | Cellar corridor | 19.8 m² | 19.8 m² | yes | yes |
| courtyard-pool-house | cellar | storage | Storage | Storage | 21.1 m² | 21.1 m² | yes | yes |
| courtyard-pool-house | cellar | hobby | Hobby room | Hobby room | 23.4 m² | 23.4 m² | yes | yes |
| courtyard-pool-house | cellar | cellar | Cellar | Cellar | 21.3 m² | 21.3 m² | yes | yes |
| courtyard-pool-house | cellar | technical | Technical room | Technical room | 20.5 m² | 20.5 m² | yes | yes |
| courtyard-pool-house | ground-floor | hall | Entrance hall | Entrance hall | 22.8 m² | 22.8 m² | yes | yes |
| courtyard-pool-house | ground-floor | wc | WC | WC | 4.4 m² | 4.4 m² | yes | yes |
| courtyard-pool-house | ground-floor | pantry | Pantry | Pantry | 4.4 m² | 4.4 m² | yes | yes |
| courtyard-pool-house | ground-floor | kitchen | Kitchen | Kitchen | 23.7 m² | 23.7 m² | yes | yes |
| courtyard-pool-house | ground-floor | dining | Dining | Dining | 30.5 m² | 30.5 m² | yes | yes |
| courtyard-pool-house | ground-floor | living | Living | Living | 48.2 m² | 48.2 m² | yes | yes |
| courtyard-pool-house | ground-floor | loggia | Loggia | Loggia | 14.5 m² | 14.5 m² | yes | yes |
| courtyard-pool-house | ground-floor | corridor | Corridor | Corridor | 18.5 m² | 18.5 m² | yes | yes |
| courtyard-pool-house | ground-floor | child-1 | Child's room 1 | Child's room 1 | 12.9 m² | 12.9 m² | yes | yes |
| courtyard-pool-house | ground-floor | child-2 | Child's room 2 | Child's room 2 | 12.9 m² | 12.9 m² | yes | yes |
| courtyard-pool-house | ground-floor | bath | Bath | Bath | 8.2 m² | 8.2 m² | yes | yes |
| courtyard-pool-house | ground-floor | master-bath | Master bath | Master bath | 9.8 m² | 9.8 m² | yes | yes |
| courtyard-pool-house | ground-floor | master | Master bedroom | Master bedroom | 21.3 m² | 21.3 m² | yes | yes |
| courtyard-pool-house | ground-floor | study | Study | Study | 11.8 m² | 11.8 m² | yes | yes |
| courtyard-pool-house | ground-floor | laundry | Laundry | Laundry | 8.4 m² | 8.4 m² | yes | yes |
| garden-veranda-house | ground-floor | hall | Entrance hall | Entrance hall | 10.1 m² | 10.1 m² | yes | yes |
| garden-veranda-house | ground-floor | study | Study | Study | 8.4 m² | 8.4 m² | yes | yes |
| garden-veranda-house | ground-floor | technical | Technical room | Technical room | 8.3 m² | 8.3 m² | yes | yes |
| garden-veranda-house | ground-floor | wc | WC | WC | 2.0 m² | 2.0 m² | yes | yes |
| garden-veranda-house | ground-floor | corridor | Corridor | Corridor | 12.6 m² | 12.6 m² | yes | yes |
| garden-veranda-house | ground-floor | kitchen | Kitchen | Kitchen | 22.7 m² | 22.7 m² | yes | yes |
| garden-veranda-house | ground-floor | dining | Dining | Dining | 18.2 m² | 18.2 m² | yes | yes |
| garden-veranda-house | ground-floor | living | Living | Living | 23.2 m² | 23.2 m² | yes | yes |
| garden-veranda-house | ground-floor | loggia | Loggia | Loggia | 7.2 m² | 7.2 m² | yes | yes |
| garden-veranda-house | ground-floor | child-1 | Child's room 1 | Child's room 1 | 12.6 m² | 12.6 m² | yes | yes |
| garden-veranda-house | ground-floor | child-2 | Child's room 2 | Child's room 2 | 12.6 m² | 12.6 m² | yes | yes |
| garden-veranda-house | ground-floor | bath | Bathroom | Bathroom | 9.1 m² | 9.1 m² | yes | yes |
| garden-veranda-house | ground-floor | master | Master bedroom | Master bedroom | 15.2 m² | 15.2 m² | yes | yes |
| garden-veranda-house | ground-floor | master-bath | Master bath | Master bath | 7.2 m² | 7.2 m² | yes | yes |
| garden-veranda-house | ground-floor | veranda | Veranda | Veranda | 50.7 m² | 50.7 m² | yes | yes |
| hillside-badminton-house | cellar | entrance | Entrance hall | Entrance hall | 14.9 m² | 14.9 m² | yes | yes |
| hillside-badminton-house | cellar | wc | WC | WC | 2.2 m² | 2.2 m² | yes | yes |
| hillside-badminton-house | cellar | lift | Lift | Lift | 2.9 m² | 2.9 m² | yes | yes |
| hillside-badminton-house | cellar | garage | Garage | Garage | 22.7 m² | 22.7 m² | yes | yes |
| hillside-badminton-house | cellar | technical | Technical room | Technical room | 10.0 m² | 10.0 m² | yes | yes |
| hillside-badminton-house | ground-floor | child-room | Child's room | Child's room | 17.1 m² | 17.1 m² | yes | yes |
| hillside-badminton-house | ground-floor | guest-room | Guest room | Guest room | 17.1 m² | 17.1 m² | yes | yes |
| hillside-badminton-house | ground-floor | hall | Corridor | Corridor | 8.6 m² | 8.6 m² | yes | yes |
| hillside-badminton-house | ground-floor | bath | Shower room | Shower room | 7.0 m² | 7.0 m² | yes | yes |
| hillside-badminton-house | ground-floor | lift | Lift | Lift | 2.9 m² | 2.9 m² | yes | yes |
| hillside-badminton-house | ground-floor | storage | Storage | Storage | 9.0 m² | 9.0 m² | yes | yes |
| hillside-badminton-house | ground-floor | loggia | Loggia | Loggia | 15.8 m² | 15.8 m² | yes | yes |
| hillside-badminton-house | upper-floor | master-bedroom | Parents' room | Parents' room | 29.2 m² | 29.2 m² | yes | yes |
| hillside-badminton-house | upper-floor | child-room | Child's room | Child's room | 19.1 m² | 19.1 m² | yes | yes |
| hillside-badminton-house | upper-floor | hall | Corridor | Corridor | 11.7 m² | 11.7 m² | yes | yes |
| hillside-badminton-house | upper-floor | bath | Bathroom | Bathroom | 6.3 m² | 6.3 m² | yes | yes |
| hillside-badminton-house | upper-floor | master-bath | Parents' bathroom | Parents' bathroom | 7.0 m² | 7.0 m² | yes | yes |
| hillside-badminton-house | upper-floor | lift | Lift | Lift | 2.9 m² | 2.9 m² | yes | yes |
| hillside-badminton-house | upper-floor | laundry | Laundry | Laundry | 9.0 m² | 9.0 m² | yes | yes |
| hillside-badminton-house | upper-floor | loggia | Loggia | Loggia | 15.8 m² | 15.8 m² | yes | yes |
| hillside-badminton-house | top-floor | living | Living | Living | 57.7 m² | 57.7 m² | yes | yes |
| hillside-badminton-house | top-floor | kitchen | Cooking | Cooking | 25.5 m² | 25.5 m² | yes | yes |
| hillside-badminton-house | top-floor | dining | Dining | Dining | 25.5 m² | 25.5 m² | yes | yes |
| hillside-badminton-house | top-floor | hall | Corridor | Corridor | 11.0 m² | 11.0 m² | yes | yes |
| hillside-badminton-house | top-floor | pantry | Pantry | Pantry | 7.0 m² | 7.0 m² | yes | yes |
| hillside-badminton-house | top-floor | wc | WC | WC | 4.2 m² | 4.2 m² | yes | yes |
| hillside-badminton-house | top-floor | lift | Lift | Lift | 2.9 m² | 2.9 m² | yes | yes |
| hillside-badminton-house | top-floor | storage | Storage | Storage | 2.2 m² | 2.2 m² | yes | yes |
| hillside-badminton-house | top-floor | loggia | Loggia | Loggia | 15.8 m² | 15.8 m² | yes | yes |
| hillside-badminton-house | top-floor | veranda | Veranda | Veranda | 51.1 m² | 51.1 m² | yes | yes |
| slope-cantilever-house | cellar | storage | Storeroom | Storeroom | 16.6 m² | 16.6 m² | yes | yes |
| slope-cantilever-house | cellar | technical | Technical room | Technical room | 15.0 m² | 15.0 m² | yes | yes |
| slope-cantilever-house | ground-floor | entrance | Entrance hall | Entrance hall | 14.3 m² | 14.3 m² | yes | yes |
| slope-cantilever-house | ground-floor | corridor | Corridor | Corridor | 6.0 m² | 6.0 m² | yes | yes |
| slope-cantilever-house | ground-floor | wc | WC | WC | 2.2 m² | 2.2 m² | yes | yes |
| slope-cantilever-house | ground-floor | laundry | Laundry | Laundry | 6.3 m² | 6.3 m² | yes | yes |
| slope-cantilever-house | ground-floor | pantry | Pantry | Pantry | 2.2 m² | 2.2 m² | yes | yes |
| slope-cantilever-house | ground-floor | kitchen | Kitchen | Kitchen | 14.1 m² | 14.1 m² | yes | yes |
| slope-cantilever-house | ground-floor | dining | Dining | Dining | 15.8 m² | 15.8 m² | yes | yes |
| slope-cantilever-house | ground-floor | living | Living | Living | 33.1 m² | 33.1 m² | yes | yes |
| slope-cantilever-house | upper-floor | bath | Bath | Bath | 5.1 m² | 5.1 m² | yes | yes |
| slope-cantilever-house | upper-floor | child-1 | Child's room 1 | Child's room 1 | 12.1 m² | 12.1 m² | yes | yes |
| slope-cantilever-house | upper-floor | child-2 | Child's room 2 | Child's room 2 | 12.1 m² | 12.1 m² | yes | yes |
| slope-cantilever-house | upper-floor | corridor | Corridor | Corridor | 15.2 m² | 15.2 m² | yes | yes |
| slope-cantilever-house | upper-floor | dressing | Dressing room | Dressing room | 4.6 m² | 4.6 m² | yes | yes |
| slope-cantilever-house | upper-floor | master-bath | Master bath | Master bath | 4.8 m² | 4.8 m² | yes | yes |
| slope-cantilever-house | upper-floor | master | Master bedroom | Master bedroom | 22.1 m² | 22.1 m² | yes | yes |
| slope-cantilever-house | upper-floor | loggia | Loggia | Loggia | 11.9 m² | 11.9 m² | yes | yes |
| stacked-box-house | cellar | hobby | Hobby room | Hobby room | 23.1 m² | 23.1 m² | yes | yes |
| stacked-box-house | cellar | storage | Storage | Storage | 4.1 m² | 4.1 m² | yes | yes |
| stacked-box-house | cellar | cellar-hall | Cellar hall | Cellar hall | 13.6 m² | 13.6 m² | yes | yes |
| stacked-box-house | cellar | cellar-wc | WC | WC | 2.0 m² | 2.0 m² | yes | yes |
| stacked-box-house | cellar | laundry | Laundry | Laundry | 8.1 m² | 8.1 m² | yes | yes |
| stacked-box-house | cellar | technical | Technical room | Technical room | 6.4 m² | 6.4 m² | yes | yes |
| stacked-box-house | ground-floor | hall | Entrance hall | Entrance hall | 7.2 m² | 7.2 m² | yes | yes |
| stacked-box-house | ground-floor | wc | WC | WC | 2.1 m² | 2.1 m² | yes | yes |
| stacked-box-house | ground-floor | kitchen | Kitchen | Kitchen | 17.7 m² | 17.7 m² | yes | yes |
| stacked-box-house | ground-floor | dining | Dining | Dining | 26.2 m² | 26.2 m² | yes | yes |
| stacked-box-house | ground-floor | living | Living | Living | 44.4 m² | 44.4 m² | yes | yes |
| stacked-box-house | middle-floor | child-1 | Child's room 1 | Child's room 1 | 21.9 m² | 21.9 m² | yes | yes |
| stacked-box-house | middle-floor | middle-hall | Corridor | Corridor | 13.6 m² | 13.6 m² | yes | yes |
| stacked-box-house | middle-floor | bath | Bathroom | Bathroom | 4.8 m² | 4.8 m² | yes | yes |
| stacked-box-house | middle-floor | shower | Shower room | Shower room | 5.0 m² | 5.0 m² | yes | yes |
| stacked-box-house | middle-floor | child-2 | Child's room 2 | Child's room 2 | 19.4 m² | 19.4 m² | yes | yes |
| stacked-box-house | middle-floor | loggia | Loggia | Loggia | 5.8 m² | 5.8 m² | yes | yes |
| stacked-box-house | top-floor | master | Master bedroom | Master bedroom | 28.4 m² | 28.4 m² | yes | yes |
| stacked-box-house | top-floor | top-hall | Corridor | Corridor | 13.5 m² | 13.5 m² | yes | yes |
| stacked-box-house | top-floor | top-bath | Bathroom | Bathroom | 5.8 m² | 5.8 m² | yes | yes |
| stacked-box-house | top-floor | guest | Guest room | Guest room | 18.2 m² | 18.2 m² | yes | yes |
| street-court-house | ground-floor | living | Living room | Living room | 46.1 m² | 46.1 m² | yes | yes |
| street-court-house | ground-floor | dining | Dining | Dining | 17.0 m² | 17.0 m² | yes | yes |
| street-court-house | ground-floor | kitchen | Kitchen | Kitchen | 15.1 m² | 15.1 m² | yes | yes |
| street-court-house | ground-floor | pantry | Pantry | Pantry | 6.9 m² | 6.9 m² | yes | yes |
| street-court-house | ground-floor | garage | Garage | Garage | 23.3 m² | 23.3 m² | yes | yes |
| street-court-house | ground-floor | hall | Hall | Hall | 10.7 m² | 10.7 m² | yes | yes |
| street-court-house | ground-floor | technical | Plant room | Plant room | 4.9 m² | 4.9 m² | yes | yes |
| street-court-house | ground-floor | wc | WC | WC | 3.6 m² | 3.6 m² | yes | yes |
| street-court-house | ground-floor | entrance | Entrance hall | Entrance hall | 17.2 m² | 17.2 m² | yes | yes |
| street-court-house | ground-floor | stair | Stair | Stair | 7.0 m² | 7.0 m² | yes | yes |
| street-court-house | first-floor | bedroom-1 | Bedroom 1 | Bedroom 1 | 20.8 m² | 20.8 m² | yes | yes |
| street-court-house | first-floor | bedroom-2 | Bedroom 2 | Bedroom 2 | 20.7 m² | 20.7 m² | yes | yes |
| street-court-house | first-floor | bath | Bath | Bath | 13.4 m² | 13.4 m² | yes | yes |
| street-court-house | first-floor | bedroom-3 | Bedroom 3 | Bedroom 3 | 13.2 m² | 13.2 m² | yes | yes |
| street-court-house | first-floor | laundry | Laundry | Laundry | 6.9 m² | 6.9 m² | yes | yes |
| street-court-house | first-floor | shower | Shower room | Shower room | 7.9 m² | 7.9 m² | yes | yes |
| street-court-house | first-floor | store | Store room | Store room | 5.8 m² | 5.8 m² | yes | yes |
| street-court-house | first-floor | bedroom-4 | Bedroom 4 | Bedroom 4 | 16.7 m² | 16.7 m² | yes | yes |
| street-court-house | first-floor | family | Family room | Family room | 20.2 m² | 20.2 m² | yes | yes |
| street-court-house | first-floor | hall | Hall | Hall | 16.9 m² | 16.9 m² | yes | yes |
| street-court-house | first-floor | stair | Stair | Stair | 7.0 m² | 7.0 m² | yes | yes |
| street-court-house | second-floor | terrace | Roof terrace | Roof terrace | 29.5 m² | 29.5 m² | yes | yes |
| street-court-house | second-floor | study | Study | Study | 18.4 m² | 18.4 m² | yes | yes |
| street-court-house | second-floor | guest | Guest room | Guest room | 18.0 m² | 18.0 m² | yes | yes |
| street-court-house | second-floor | shower | Shower room | Shower room | 6.9 m² | 6.9 m² | yes | yes |
| street-court-house | second-floor | hall | Hall | Hall | 18.7 m² | 18.7 m² | yes | yes |
| street-court-house | second-floor | bath | Main bath | Main bath | 15.4 m² | 15.4 m² | yes | yes |
| street-court-house | second-floor | stair | Stair | Stair | 7.0 m² | 7.0 m² | yes | yes |
| street-court-house | second-floor | store | Store room | Store room | 7.3 m² | 7.3 m² | yes | yes |
| street-court-house | second-floor | dressing | Dressing room | Dressing room | 7.4 m² | 7.4 m² | yes | yes |
| street-court-house | second-floor | main-bedroom | Main bedroom | Main bedroom | 37.4 m² | 37.4 m² | yes | yes |
| street-court-house | second-floor | loggia | Loggia | Loggia | 13.1 m² | 13.1 m² | yes | yes |
| twin-cantilever-house | ground-floor | hall | Entrance hall | Entrance hall | 15.83 m² | 15.83 m² | yes | yes |
| twin-cantilever-house | ground-floor | shower-bath | Shower bath | Shower bath | 5.32 m² | 5.32 m² | yes | yes |
| twin-cantilever-house | ground-floor | pantry | Pantry | Pantry | 4.34 m² | 4.34 m² | yes | yes |
| twin-cantilever-house | ground-floor | cloakroom | Cloakroom | Cloakroom | 5.58 m² | 5.58 m² | yes | yes |
| twin-cantilever-house | ground-floor | dining | Dining | Dining | 24.80 m² | 24.80 m² | yes | yes |
| twin-cantilever-house | ground-floor | kitchen | Kitchen | Kitchen | 20.14 m² | 20.14 m² | yes | yes |
| twin-cantilever-house | ground-floor | utility | Utility room | Utility room | 6.84 m² | 6.84 m² | yes | yes |
| twin-cantilever-house | ground-floor | living | Living | Living | 34.56 m² | 34.56 m² | yes | yes |
| twin-cantilever-house | upper-floor | child-1 | Child 1 | Child 1 | 12.81 m² | 12.81 m² | yes | yes |
| twin-cantilever-house | upper-floor | child-2 | Child 2 | Child 2 | 12.81 m² | 12.81 m² | yes | yes |
| twin-cantilever-house | upper-floor | corridor | Hallway | Hallway | 19.45 m² | 19.45 m² | yes | yes |
| twin-cantilever-house | upper-floor | stair | Stair | Stair | 5.06 m² | 5.06 m² | yes | yes |
| twin-cantilever-house | upper-floor | bathroom | Bathroom | Bathroom | 10.14 m² | 10.14 m² | yes | yes |
| twin-cantilever-house | upper-floor | study | Study | Study | 12.68 m² | 12.68 m² | yes | yes |
| twin-cantilever-house | upper-floor | master-bath | Master bathroom | Master bathroom | 10.53 m² | 10.53 m² | yes | yes |
| twin-cantilever-house | upper-floor | dressing | Dressing room | Dressing room | 8.33 m² | 8.33 m² | yes | yes |
| twin-cantilever-house | upper-floor | master-bedroom | Master bedroom | Master bedroom | 26.04 m² | 26.04 m² | yes | yes |
| twin-cantilever-house | upper-floor | loggia | Loggia | Loggia | 9.92 m² | 9.92 m² | yes | yes |
| twin-cantilever-house | upper-floor | east-terrace | East roof terrace | East roof terrace | 25.92 m² | 25.92 m² | yes | yes |
| twin-cantilever-house | upper-floor | west-terrace | West roof terrace | West roof terrace | 33.12 m² | 33.12 m² | yes | yes |

## Room title text details

| house | storey | scale | room | title EN | anchor in room | box in room | overlapping fixtures | paper mm | model m | chars |
|---|---|---|---|---|---|---|---|---|---|---|
| corner-football-house | ground-floor | 1:50 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.125 | 7 |
| corner-football-house | ground-floor | 1:100 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.25 | 7 |
| corner-football-house | ground-floor | 1:50 | dining | Dining | yes | yes | none | 2.5 | 0.125 | 6 |
| corner-football-house | ground-floor | 1:100 | dining | Dining | yes | yes | none | 2.5 | 0.25 | 6 |
| corner-football-house | ground-floor | 1:50 | living | Living | yes | yes | none | 2.5 | 0.125 | 6 |
| corner-football-house | ground-floor | 1:100 | living | Living | yes | yes | none | 2.5 | 0.25 | 6 |
| corner-football-house | ground-floor | 1:50 | hall | Entrance hall | yes | yes | none | 2.5 | 0.125 | 13 |
| corner-football-house | ground-floor | 1:100 | hall | Entrance hall | yes | yes | none | 2.5 | 0.25 | 13 |
| corner-football-house | ground-floor | 1:50 | corridor | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| corner-football-house | ground-floor | 1:100 | corridor | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| corner-football-house | ground-floor | 1:50 | cloakroom | Cloakroom | yes | yes | none | 2.5 | 0.125 | 9 |
| corner-football-house | ground-floor | 1:100 | cloakroom | Cloakroom | yes | yes | none | 2.5 | 0.25 | 9 |
| corner-football-house | ground-floor | 1:50 | wc | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| corner-football-house | ground-floor | 1:100 | wc | WC | yes | yes | none | 2.5 | 0.25 | 2 |
| corner-football-house | ground-floor | 1:50 | office | Office | yes | yes | none | 2.5 | 0.125 | 6 |
| corner-football-house | ground-floor | 1:100 | office | Office | yes | yes | none | 2.5 | 0.25 | 6 |
| corner-football-house | ground-floor | 1:50 | technical | Plant room | yes | yes | none | 2.5 | 0.125 | 10 |
| corner-football-house | ground-floor | 1:100 | technical | Plant room | yes | yes | none | 2.5 | 0.25 | 10 |
| corner-football-house | ground-floor | 1:50 | guest | Guest room | yes | yes | none | 2.5 | 0.125 | 10 |
| corner-football-house | ground-floor | 1:100 | guest | Guest room | yes | yes | none | 2.5 | 0.25 | 10 |
| corner-football-house | ground-floor | 1:50 | shower | Shower room | yes | yes | none | 2.5 | 0.125 | 11 |
| corner-football-house | ground-floor | 1:100 | shower | Shower room | yes | yes | none | 2.5 | 0.25 | 11 |
| corner-football-house | ground-floor | 1:50 | pantry | Pantry | yes | yes | none | 2.5 | 0.125 | 6 |
| corner-football-house | ground-floor | 1:100 | pantry | Pantry | yes | yes | none | 2.5 | 0.25 | 6 |
| corner-football-house | upper-floor | 1:50 | loggia-east | Loggia | yes | yes | none | 2.2 | 0.11 | 6 |
| corner-football-house | upper-floor | 1:100 | loggia-east | Loggia | yes | yes | none | 2.2 | 0.22 | 6 |
| corner-football-house | upper-floor | 1:50 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.125 | 14 |
| corner-football-house | upper-floor | 1:100 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.25 | 14 |
| corner-football-house | upper-floor | 1:50 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.125 | 14 |
| corner-football-house | upper-floor | 1:100 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.25 | 14 |
| corner-football-house | upper-floor | 1:50 | child-3 | Child's room 3 | yes | yes | none | 2.5 | 0.125 | 14 |
| corner-football-house | upper-floor | 1:100 | child-3 | Child's room 3 | yes | yes | none | 2.5 | 0.25 | 14 |
| corner-football-house | upper-floor | 1:50 | corridor-upper | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| corner-football-house | upper-floor | 1:100 | corridor-upper | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| corner-football-house | upper-floor | 1:50 | linen | Linen | yes | yes | none | 2.5 | 0.125 | 5 |
| corner-football-house | upper-floor | 1:100 | linen | Linen | yes | yes | none | 2.5 | 0.25 | 5 |
| corner-football-house | upper-floor | 1:50 | bath | Bathroom | yes | yes | none | 2.5 | 0.125 | 8 |
| corner-football-house | upper-floor | 1:100 | bath | Bathroom | yes | yes | none | 2.5 | 0.25 | 8 |
| corner-football-house | upper-floor | 1:50 | laundry | Laundry | yes | yes | none | 2.5 | 0.125 | 7 |
| corner-football-house | upper-floor | 1:100 | laundry | Laundry | yes | yes | none | 2.5 | 0.25 | 7 |
| corner-football-house | upper-floor | 1:50 | wc-upper | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| corner-football-house | upper-floor | 1:100 | wc-upper | WC | yes | yes | none | 2.5 | 0.25 | 2 |
| corner-football-house | upper-floor | 1:50 | lobby-upper | Lobby | yes | yes | none | 2.5 | 0.125 | 5 |
| corner-football-house | upper-floor | 1:100 | lobby-upper | Lobby | yes | yes | none | 2.5 | 0.25 | 5 |
| corner-football-house | upper-floor | 1:50 | play | Playroom | yes | yes | none | 2.5 | 0.125 | 8 |
| corner-football-house | upper-floor | 1:100 | play | Playroom | yes | yes | none | 2.5 | 0.25 | 8 |
| corner-football-house | upper-floor | 1:50 | gallery | Gallery | yes | yes | none | 2.5 | 0.125 | 7 |
| corner-football-house | upper-floor | 1:100 | gallery | Gallery | yes | yes | none | 2.5 | 0.25 | 7 |
| corner-football-house | upper-floor | 1:50 | terrace | Terrace | yes | yes | none | 2.2 | 0.11 | 7 |
| corner-football-house | upper-floor | 1:100 | terrace | Terrace | yes | yes | none | 2.2 | 0.22 | 7 |
| corner-football-house | upper-floor | 1:50 | master | Master bedroom | yes | yes | none | 2.5 | 0.125 | 14 |
| corner-football-house | upper-floor | 1:100 | master | Master bedroom | yes | yes | none | 2.5 | 0.25 | 14 |
| corner-football-house | upper-floor | 1:50 | dressing | Dressing room | yes | yes | none | 2.5 | 0.125 | 13 |
| corner-football-house | upper-floor | 1:100 | dressing | Dressing room | yes | yes | none | 2.5 | 0.25 | 13 |
| corner-football-house | upper-floor | 1:50 | master-bath | Master bath | yes | yes | none | 2.5 | 0.125 | 11 |
| corner-football-house | upper-floor | 1:100 | master-bath | Master bath | yes | yes | none | 2.5 | 0.25 | 11 |
| corner-football-house | upper-floor | 1:50 | loggia-master | Loggia | yes | yes | none | 2.2 | 0.11 | 6 |
| corner-football-house | upper-floor | 1:100 | loggia-master | Loggia | yes | yes | none | 2.2 | 0.22 | 6 |
| courtyard-pool-house | cellar | 1:50 | cellar-corridor | Cellar corridor | yes | yes | none | 2.5 | 0.125 | 15 |
| courtyard-pool-house | cellar | 1:100 | cellar-corridor | Cellar corridor | yes | yes | none | 2.5 | 0.25 | 15 |
| courtyard-pool-house | cellar | 1:50 | storage | Storage | yes | yes | none | 2.5 | 0.125 | 7 |
| courtyard-pool-house | cellar | 1:100 | storage | Storage | yes | yes | none | 2.5 | 0.25 | 7 |
| courtyard-pool-house | cellar | 1:50 | hobby | Hobby room | yes | yes | none | 2.5 | 0.125 | 10 |
| courtyard-pool-house | cellar | 1:100 | hobby | Hobby room | yes | yes | none | 2.5 | 0.25 | 10 |
| courtyard-pool-house | cellar | 1:50 | cellar | Cellar | yes | yes | none | 2.5 | 0.125 | 6 |
| courtyard-pool-house | cellar | 1:100 | cellar | Cellar | yes | yes | none | 2.5 | 0.25 | 6 |
| courtyard-pool-house | cellar | 1:50 | technical | Technical room | yes | yes | none | 2.5 | 0.125 | 14 |
| courtyard-pool-house | cellar | 1:100 | technical | Technical room | yes | yes | none | 2.5 | 0.25 | 14 |
| courtyard-pool-house | ground-floor | 1:50 | hall | Entrance hall | yes | yes | none | 2.5 | 0.125 | 13 |
| courtyard-pool-house | ground-floor | 1:100 | hall | Entrance hall | yes | yes | none | 2.5 | 0.25 | 13 |
| courtyard-pool-house | ground-floor | 1:50 | wc | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| courtyard-pool-house | ground-floor | 1:100 | wc | WC | yes | yes | none | 2.5 | 0.25 | 2 |
| courtyard-pool-house | ground-floor | 1:50 | pantry | Pantry | yes | yes | none | 2.5 | 0.125 | 6 |
| courtyard-pool-house | ground-floor | 1:100 | pantry | Pantry | yes | yes | none | 2.5 | 0.25 | 6 |
| courtyard-pool-house | ground-floor | 1:50 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.125 | 7 |
| courtyard-pool-house | ground-floor | 1:100 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.25 | 7 |
| courtyard-pool-house | ground-floor | 1:50 | dining | Dining | yes | yes | none | 2.5 | 0.125 | 6 |
| courtyard-pool-house | ground-floor | 1:100 | dining | Dining | yes | yes | none | 2.5 | 0.25 | 6 |
| courtyard-pool-house | ground-floor | 1:50 | living | Living | yes | yes | none | 2.5 | 0.125 | 6 |
| courtyard-pool-house | ground-floor | 1:100 | living | Living | yes | yes | none | 2.5 | 0.25 | 6 |
| courtyard-pool-house | ground-floor | 1:50 | loggia | Loggia | yes | yes | none | 2.5 | 0.125 | 6 |
| courtyard-pool-house | ground-floor | 1:100 | loggia | Loggia | yes | yes | none | 2.5 | 0.25 | 6 |
| courtyard-pool-house | ground-floor | 1:50 | corridor | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| courtyard-pool-house | ground-floor | 1:100 | corridor | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| courtyard-pool-house | ground-floor | 1:50 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.125 | 14 |
| courtyard-pool-house | ground-floor | 1:100 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.25 | 14 |
| courtyard-pool-house | ground-floor | 1:50 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.125 | 14 |
| courtyard-pool-house | ground-floor | 1:100 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.25 | 14 |
| courtyard-pool-house | ground-floor | 1:50 | bath | Bath | yes | yes | none | 2.5 | 0.125 | 4 |
| courtyard-pool-house | ground-floor | 1:100 | bath | Bath | yes | yes | none | 2.5 | 0.25 | 4 |
| courtyard-pool-house | ground-floor | 1:50 | master-bath | Master bath | yes | yes | none | 2.5 | 0.125 | 11 |
| courtyard-pool-house | ground-floor | 1:100 | master-bath | Master bath | yes | yes | none | 2.5 | 0.25 | 11 |
| courtyard-pool-house | ground-floor | 1:50 | master | Master bedroom | yes | yes | none | 2.5 | 0.125 | 14 |
| courtyard-pool-house | ground-floor | 1:100 | master | Master bedroom | yes | yes | none | 2.5 | 0.25 | 14 |
| courtyard-pool-house | ground-floor | 1:50 | study | Study | yes | yes | none | 2.5 | 0.125 | 5 |
| courtyard-pool-house | ground-floor | 1:100 | study | Study | yes | yes | none | 2.5 | 0.25 | 5 |
| courtyard-pool-house | ground-floor | 1:50 | laundry | Laundry | yes | yes | none | 2.5 | 0.125 | 7 |
| courtyard-pool-house | ground-floor | 1:100 | laundry | Laundry | yes | yes | none | 2.5 | 0.25 | 7 |
| garden-veranda-house | ground-floor | 1:50 | hall | Entrance hall | yes | yes | none | 2.5 | 0.125 | 13 |
| garden-veranda-house | ground-floor | 1:100 | hall | Entrance hall | yes | yes | none | 2.5 | 0.25 | 13 |
| garden-veranda-house | ground-floor | 1:50 | study | Study | yes | yes | none | 2.5 | 0.125 | 5 |
| garden-veranda-house | ground-floor | 1:100 | study | Study | yes | yes | none | 2.5 | 0.25 | 5 |
| garden-veranda-house | ground-floor | 1:50 | technical | Technical room | yes | yes | none | 2.5 | 0.125 | 14 |
| garden-veranda-house | ground-floor | 1:100 | technical | Technical room | yes | yes | none | 2.5 | 0.25 | 14 |
| garden-veranda-house | ground-floor | 1:50 | wc | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| garden-veranda-house | ground-floor | 1:100 | wc | WC | yes | yes | none | 2.5 | 0.25 | 2 |
| garden-veranda-house | ground-floor | 1:50 | corridor | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| garden-veranda-house | ground-floor | 1:100 | corridor | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| garden-veranda-house | ground-floor | 1:50 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.125 | 7 |
| garden-veranda-house | ground-floor | 1:100 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.25 | 7 |
| garden-veranda-house | ground-floor | 1:50 | dining | Dining | yes | yes | none | 2.5 | 0.125 | 6 |
| garden-veranda-house | ground-floor | 1:100 | dining | Dining | yes | yes | none | 2.5 | 0.25 | 6 |
| garden-veranda-house | ground-floor | 1:50 | living | Living | yes | yes | none | 2.5 | 0.125 | 6 |
| garden-veranda-house | ground-floor | 1:100 | living | Living | yes | yes | none | 2.5 | 0.25 | 6 |
| garden-veranda-house | ground-floor | 1:50 | loggia | Loggia | yes | yes | none | 2.5 | 0.125 | 6 |
| garden-veranda-house | ground-floor | 1:100 | loggia | Loggia | yes | yes | none | 2.5 | 0.25 | 6 |
| garden-veranda-house | ground-floor | 1:50 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.125 | 14 |
| garden-veranda-house | ground-floor | 1:100 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.25 | 14 |
| garden-veranda-house | ground-floor | 1:50 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.125 | 14 |
| garden-veranda-house | ground-floor | 1:100 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.25 | 14 |
| garden-veranda-house | ground-floor | 1:50 | bath | Bathroom | yes | yes | none | 2.5 | 0.125 | 8 |
| garden-veranda-house | ground-floor | 1:100 | bath | Bathroom | yes | yes | none | 2.5 | 0.25 | 8 |
| garden-veranda-house | ground-floor | 1:50 | master | Master bedroom | yes | yes | none | 2.5 | 0.125 | 14 |
| garden-veranda-house | ground-floor | 1:100 | master | Master bedroom | yes | yes | none | 2.5 | 0.25 | 14 |
| garden-veranda-house | ground-floor | 1:50 | master-bath | Master bath | yes | yes | none | 2.5 | 0.125 | 11 |
| garden-veranda-house | ground-floor | 1:100 | master-bath | Master bath | yes | yes | none | 2.5 | 0.25 | 11 |
| garden-veranda-house | ground-floor | 1:50 | veranda | Veranda | yes | yes | none | 2.2 | 0.11 | 7 |
| garden-veranda-house | ground-floor | 1:100 | veranda | Veranda | yes | yes | none | 2.2 | 0.22 | 7 |
| hillside-badminton-house | cellar | 1:50 | entrance | Entrance hall | yes | yes | none | 2.5 | 0.125 | 13 |
| hillside-badminton-house | cellar | 1:100 | entrance | Entrance hall | yes | yes | none | 2.5 | 0.25 | 13 |
| hillside-badminton-house | cellar | 1:50 | wc | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| hillside-badminton-house | cellar | 1:100 | wc | WC | yes | yes | none | 2.5 | 0.25 | 2 |
| hillside-badminton-house | cellar | 1:50 | lift | Lift | yes | yes | none | 2.5 | 0.125 | 4 |
| hillside-badminton-house | cellar | 1:100 | lift | Lift | yes | yes | none | 2.5 | 0.25 | 4 |
| hillside-badminton-house | cellar | 1:50 | garage | Garage | yes | yes | none | 2.5 | 0.125 | 6 |
| hillside-badminton-house | cellar | 1:100 | garage | Garage | yes | yes | none | 2.5 | 0.25 | 6 |
| hillside-badminton-house | cellar | 1:50 | technical | Technical room | yes | yes | none | 2.5 | 0.125 | 14 |
| hillside-badminton-house | cellar | 1:100 | technical | Technical room | yes | yes | none | 2.5 | 0.25 | 14 |
| hillside-badminton-house | ground-floor | 1:50 | child-room | Child's room | yes | yes | none | 2.5 | 0.125 | 12 |
| hillside-badminton-house | ground-floor | 1:100 | child-room | Child's room | yes | yes | none | 2.5 | 0.25 | 12 |
| hillside-badminton-house | ground-floor | 1:50 | guest-room | Guest room | yes | yes | none | 2.5 | 0.125 | 10 |
| hillside-badminton-house | ground-floor | 1:100 | guest-room | Guest room | yes | yes | none | 2.5 | 0.25 | 10 |
| hillside-badminton-house | ground-floor | 1:50 | hall | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| hillside-badminton-house | ground-floor | 1:100 | hall | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| hillside-badminton-house | ground-floor | 1:50 | bath | Shower room | yes | yes | none | 2.5 | 0.125 | 11 |
| hillside-badminton-house | ground-floor | 1:100 | bath | Shower room | yes | yes | none | 2.5 | 0.25 | 11 |
| hillside-badminton-house | ground-floor | 1:50 | lift | Lift | yes | yes | none | 2.5 | 0.125 | 4 |
| hillside-badminton-house | ground-floor | 1:100 | lift | Lift | yes | yes | none | 2.5 | 0.25 | 4 |
| hillside-badminton-house | ground-floor | 1:50 | storage | Storage | yes | yes | none | 2.5 | 0.125 | 7 |
| hillside-badminton-house | ground-floor | 1:100 | storage | Storage | yes | yes | none | 2.5 | 0.25 | 7 |
| hillside-badminton-house | ground-floor | 1:50 | loggia | Loggia | yes | yes | none | 2.2 | 0.11 | 6 |
| hillside-badminton-house | ground-floor | 1:100 | loggia | Loggia | yes | yes | none | 2.2 | 0.22 | 6 |
| hillside-badminton-house | upper-floor | 1:50 | master-bedroom | Parents' room | yes | yes | none | 2.5 | 0.125 | 13 |
| hillside-badminton-house | upper-floor | 1:100 | master-bedroom | Parents' room | yes | yes | none | 2.5 | 0.25 | 13 |
| hillside-badminton-house | upper-floor | 1:50 | child-room | Child's room | yes | yes | none | 2.5 | 0.125 | 12 |
| hillside-badminton-house | upper-floor | 1:100 | child-room | Child's room | yes | yes | none | 2.5 | 0.25 | 12 |
| hillside-badminton-house | upper-floor | 1:50 | hall | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| hillside-badminton-house | upper-floor | 1:100 | hall | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| hillside-badminton-house | upper-floor | 1:50 | bath | Bathroom | yes | yes | none | 2.5 | 0.125 | 8 |
| hillside-badminton-house | upper-floor | 1:100 | bath | Bathroom | yes | yes | none | 2.5 | 0.25 | 8 |
| hillside-badminton-house | upper-floor | 1:50 | master-bath | Parents' bathroom | yes | yes | none | 2.5 | 0.125 | 17 |
| hillside-badminton-house | upper-floor | 1:100 | master-bath | Parents' bathroom | yes | yes | none | 1.8 | 0.18 | 17 |
| hillside-badminton-house | upper-floor | 1:50 | lift | Lift | yes | yes | none | 2.5 | 0.125 | 4 |
| hillside-badminton-house | upper-floor | 1:100 | lift | Lift | yes | yes | none | 2.5 | 0.25 | 4 |
| hillside-badminton-house | upper-floor | 1:50 | laundry | Laundry | yes | yes | none | 2.5 | 0.125 | 7 |
| hillside-badminton-house | upper-floor | 1:100 | laundry | Laundry | yes | yes | none | 2.5 | 0.25 | 7 |
| hillside-badminton-house | upper-floor | 1:50 | loggia | Loggia | yes | yes | none | 2.2 | 0.11 | 6 |
| hillside-badminton-house | upper-floor | 1:100 | loggia | Loggia | yes | yes | none | 2.2 | 0.22 | 6 |
| hillside-badminton-house | top-floor | 1:50 | living | Living | yes | yes | none | 2.5 | 0.125 | 6 |
| hillside-badminton-house | top-floor | 1:100 | living | Living | yes | yes | none | 2.5 | 0.25 | 6 |
| hillside-badminton-house | top-floor | 1:50 | kitchen | Cooking | yes | yes | none | 2.5 | 0.125 | 7 |
| hillside-badminton-house | top-floor | 1:100 | kitchen | Cooking | yes | yes | none | 2.5 | 0.25 | 7 |
| hillside-badminton-house | top-floor | 1:50 | dining | Dining | yes | yes | none | 2.5 | 0.125 | 6 |
| hillside-badminton-house | top-floor | 1:100 | dining | Dining | yes | yes | none | 2.5 | 0.25 | 6 |
| hillside-badminton-house | top-floor | 1:50 | hall | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| hillside-badminton-house | top-floor | 1:100 | hall | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| hillside-badminton-house | top-floor | 1:50 | pantry | Pantry | yes | yes | none | 2.5 | 0.125 | 6 |
| hillside-badminton-house | top-floor | 1:100 | pantry | Pantry | yes | yes | none | 2.5 | 0.25 | 6 |
| hillside-badminton-house | top-floor | 1:50 | wc | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| hillside-badminton-house | top-floor | 1:100 | wc | WC | yes | yes | none | 2.5 | 0.25 | 2 |
| hillside-badminton-house | top-floor | 1:50 | lift | Lift | yes | yes | none | 2.5 | 0.125 | 4 |
| hillside-badminton-house | top-floor | 1:100 | lift | Lift | yes | yes | none | 2.5 | 0.25 | 4 |
| hillside-badminton-house | top-floor | 1:50 | storage | Storage | yes | yes | none | 1.8 | 0.09 | 7 |
| hillside-badminton-house | top-floor | 1:100 | storage | Storage | yes | yes | none | 1.8 | 0.18 | 7 |
| hillside-badminton-house | top-floor | 1:50 | loggia | Loggia | yes | yes | none | 2.2 | 0.11 | 6 |
| hillside-badminton-house | top-floor | 1:100 | loggia | Loggia | yes | yes | none | 2.2 | 0.22 | 6 |
| hillside-badminton-house | top-floor | 1:50 | veranda | Veranda | yes | yes | none | 2.2 | 0.11 | 7 |
| hillside-badminton-house | top-floor | 1:100 | veranda | Veranda | yes | yes | none | 2.2 | 0.22 | 7 |
| slope-cantilever-house | cellar | 1:50 | storage | Storeroom | yes | yes | none | 2.5 | 0.125 | 9 |
| slope-cantilever-house | cellar | 1:100 | storage | Storeroom | yes | yes | none | 2.5 | 0.25 | 9 |
| slope-cantilever-house | cellar | 1:50 | technical | Technical room | yes | yes | none | 2.5 | 0.125 | 14 |
| slope-cantilever-house | cellar | 1:100 | technical | Technical room | yes | yes | none | 2.5 | 0.25 | 14 |
| slope-cantilever-house | ground-floor | 1:50 | entrance | Entrance hall | yes | yes | none | 2.5 | 0.125 | 13 |
| slope-cantilever-house | ground-floor | 1:100 | entrance | Entrance hall | yes | yes | none | 2.5 | 0.25 | 13 |
| slope-cantilever-house | ground-floor | 1:50 | corridor | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| slope-cantilever-house | ground-floor | 1:100 | corridor | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| slope-cantilever-house | ground-floor | 1:50 | wc | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| slope-cantilever-house | ground-floor | 1:100 | wc | WC | yes | yes | none | 2.5 | 0.25 | 2 |
| slope-cantilever-house | ground-floor | 1:50 | laundry | Laundry | yes | yes | none | 2.5 | 0.125 | 7 |
| slope-cantilever-house | ground-floor | 1:100 | laundry | Laundry | yes | yes | none | 2.5 | 0.25 | 7 |
| slope-cantilever-house | ground-floor | 1:50 | pantry | Pantry | yes | yes | none | 2.5 | 0.125 | 6 |
| slope-cantilever-house | ground-floor | 1:100 | pantry | Pantry | yes | yes | none | 2.5 | 0.25 | 6 |
| slope-cantilever-house | ground-floor | 1:50 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.125 | 7 |
| slope-cantilever-house | ground-floor | 1:100 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.25 | 7 |
| slope-cantilever-house | ground-floor | 1:50 | dining | Dining | yes | yes | none | 2.5 | 0.125 | 6 |
| slope-cantilever-house | ground-floor | 1:100 | dining | Dining | yes | yes | none | 2.5 | 0.25 | 6 |
| slope-cantilever-house | ground-floor | 1:50 | living | Living | yes | yes | none | 2.5 | 0.125 | 6 |
| slope-cantilever-house | ground-floor | 1:100 | living | Living | yes | yes | none | 2.5 | 0.25 | 6 |
| slope-cantilever-house | upper-floor | 1:50 | bath | Bath | yes | yes | none | 2.5 | 0.125 | 4 |
| slope-cantilever-house | upper-floor | 1:100 | bath | Bath | yes | yes | none | 2.5 | 0.25 | 4 |
| slope-cantilever-house | upper-floor | 1:50 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.125 | 14 |
| slope-cantilever-house | upper-floor | 1:100 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.25 | 14 |
| slope-cantilever-house | upper-floor | 1:50 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.125 | 14 |
| slope-cantilever-house | upper-floor | 1:100 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.25 | 14 |
| slope-cantilever-house | upper-floor | 1:50 | corridor | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| slope-cantilever-house | upper-floor | 1:100 | corridor | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| slope-cantilever-house | upper-floor | 1:50 | dressing | Dressing room | yes | yes | none | 2.5 | 0.125 | 13 |
| slope-cantilever-house | upper-floor | 1:100 | dressing | Dressing room | yes | yes | none | 2.5 | 0.25 | 13 |
| slope-cantilever-house | upper-floor | 1:50 | master-bath | Master bath | yes | yes | none | 2.5 | 0.125 | 11 |
| slope-cantilever-house | upper-floor | 1:100 | master-bath | Master bath | yes | yes | none | 2.5 | 0.25 | 11 |
| slope-cantilever-house | upper-floor | 1:50 | master | Master bedroom | yes | yes | none | 2.5 | 0.125 | 14 |
| slope-cantilever-house | upper-floor | 1:100 | master | Master bedroom | yes | yes | none | 2.5 | 0.25 | 14 |
| slope-cantilever-house | upper-floor | 1:50 | loggia | Loggia | yes | yes | none | 2.5 | 0.125 | 6 |
| slope-cantilever-house | upper-floor | 1:100 | loggia | Loggia | yes | yes | none | 2.5 | 0.25 | 6 |
| stacked-box-house | cellar | 1:50 | hobby | Hobby room | yes | yes | none | 2.5 | 0.125 | 10 |
| stacked-box-house | cellar | 1:100 | hobby | Hobby room | yes | yes | none | 2.5 | 0.25 | 10 |
| stacked-box-house | cellar | 1:50 | storage | Storage | yes | yes | none | 2.5 | 0.125 | 7 |
| stacked-box-house | cellar | 1:100 | storage | Storage | yes | yes | none | 1.8 | 0.18 | 7 |
| stacked-box-house | cellar | 1:50 | cellar-hall | Cellar hall | yes | yes | none | 2.5 | 0.125 | 11 |
| stacked-box-house | cellar | 1:100 | cellar-hall | Cellar hall | yes | yes | none | 2.5 | 0.25 | 11 |
| stacked-box-house | cellar | 1:50 | cellar-wc | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| stacked-box-house | cellar | 1:100 | cellar-wc | WC | yes | yes | none | 1.8 | 0.18 | 2 |
| stacked-box-house | cellar | 1:50 | laundry | Laundry | yes | yes | none | 2.5 | 0.125 | 7 |
| stacked-box-house | cellar | 1:100 | laundry | Laundry | yes | yes | none | 2.5 | 0.25 | 7 |
| stacked-box-house | cellar | 1:50 | technical | Technical room | yes | yes | none | 2.5 | 0.125 | 14 |
| stacked-box-house | cellar | 1:100 | technical | Technical room | yes | yes | none | 1.8 | 0.18 | 14 |
| stacked-box-house | ground-floor | 1:50 | hall | Entrance hall | yes | yes | none | 2.5 | 0.125 | 13 |
| stacked-box-house | ground-floor | 1:100 | hall | Entrance hall | yes | yes | none | 1.8 | 0.18 | 13 |
| stacked-box-house | ground-floor | 1:50 | wc | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| stacked-box-house | ground-floor | 1:100 | wc | WC | yes | yes | none | 2.5 | 0.25 | 2 |
| stacked-box-house | ground-floor | 1:50 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.125 | 7 |
| stacked-box-house | ground-floor | 1:100 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.25 | 7 |
| stacked-box-house | ground-floor | 1:50 | dining | Dining | yes | yes | none | 2.5 | 0.125 | 6 |
| stacked-box-house | ground-floor | 1:100 | dining | Dining | yes | yes | none | 2.5 | 0.25 | 6 |
| stacked-box-house | ground-floor | 1:50 | living | Living | yes | yes | none | 2.5 | 0.125 | 6 |
| stacked-box-house | ground-floor | 1:100 | living | Living | yes | yes | none | 2.5 | 0.25 | 6 |
| stacked-box-house | middle-floor | 1:50 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.125 | 14 |
| stacked-box-house | middle-floor | 1:100 | child-1 | Child's room 1 | yes | yes | none | 2.5 | 0.25 | 14 |
| stacked-box-house | middle-floor | 1:50 | middle-hall | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| stacked-box-house | middle-floor | 1:100 | middle-hall | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| stacked-box-house | middle-floor | 1:50 | bath | Bathroom | yes | yes | none | 2.5 | 0.125 | 8 |
| stacked-box-house | middle-floor | 1:100 | bath | Bathroom | yes | yes | none | 1.8 | 0.18 | 8 |
| stacked-box-house | middle-floor | 1:50 | shower | Shower room | yes | yes | none | 2.5 | 0.125 | 11 |
| stacked-box-house | middle-floor | 1:100 | shower | Shower room | yes | yes | none | 1.8 | 0.18 | 11 |
| stacked-box-house | middle-floor | 1:50 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.125 | 14 |
| stacked-box-house | middle-floor | 1:100 | child-2 | Child's room 2 | yes | yes | none | 2.5 | 0.25 | 14 |
| stacked-box-house | middle-floor | 1:50 | loggia | Loggia | yes | yes | none | 2.5 | 0.125 | 6 |
| stacked-box-house | middle-floor | 1:100 | loggia | Loggia | yes | yes | none | 2.5 | 0.25 | 6 |
| stacked-box-house | top-floor | 1:50 | master | Master bedroom | yes | yes | none | 2.5 | 0.125 | 14 |
| stacked-box-house | top-floor | 1:100 | master | Master bedroom | yes | yes | none | 2.5 | 0.25 | 14 |
| stacked-box-house | top-floor | 1:50 | top-hall | Corridor | yes | yes | none | 2.5 | 0.125 | 8 |
| stacked-box-house | top-floor | 1:100 | top-hall | Corridor | yes | yes | none | 2.5 | 0.25 | 8 |
| stacked-box-house | top-floor | 1:50 | top-bath | Bathroom | yes | yes | none | 2.5 | 0.125 | 8 |
| stacked-box-house | top-floor | 1:100 | top-bath | Bathroom | yes | yes | none | 1.8 | 0.18 | 8 |
| stacked-box-house | top-floor | 1:50 | guest | Guest room | yes | yes | none | 2.5 | 0.125 | 10 |
| stacked-box-house | top-floor | 1:100 | guest | Guest room | yes | yes | none | 2.5 | 0.25 | 10 |
| street-court-house | ground-floor | 1:50 | living | Living room | yes | yes | none | 2.5 | 0.125 | 11 |
| street-court-house | ground-floor | 1:100 | living | Living room | yes | yes | none | 2.5 | 0.25 | 11 |
| street-court-house | ground-floor | 1:50 | dining | Dining | yes | yes | none | 2.5 | 0.125 | 6 |
| street-court-house | ground-floor | 1:100 | dining | Dining | yes | yes | none | 2.5 | 0.25 | 6 |
| street-court-house | ground-floor | 1:50 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.125 | 7 |
| street-court-house | ground-floor | 1:100 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.25 | 7 |
| street-court-house | ground-floor | 1:50 | pantry | Pantry | yes | yes | none | 2.5 | 0.125 | 6 |
| street-court-house | ground-floor | 1:100 | pantry | Pantry | yes | yes | none | 2.5 | 0.25 | 6 |
| street-court-house | ground-floor | 1:50 | garage | Garage | yes | yes | none | 2.5 | 0.125 | 6 |
| street-court-house | ground-floor | 1:100 | garage | Garage | yes | yes | none | 2.5 | 0.25 | 6 |
| street-court-house | ground-floor | 1:50 | hall | Hall | yes | yes | none | 2.5 | 0.125 | 4 |
| street-court-house | ground-floor | 1:100 | hall | Hall | yes | yes | none | 2.5 | 0.25 | 4 |
| street-court-house | ground-floor | 1:50 | technical | Plant room | yes | yes | none | 2.5 | 0.125 | 10 |
| street-court-house | ground-floor | 1:100 | technical | Plant room | yes | yes | none | 2.5 | 0.25 | 10 |
| street-court-house | ground-floor | 1:50 | wc | WC | yes | yes | none | 2.5 | 0.125 | 2 |
| street-court-house | ground-floor | 1:100 | wc | WC | yes | yes | none | 2.5 | 0.25 | 2 |
| street-court-house | ground-floor | 1:50 | entrance | Entrance hall | yes | yes | none | 2.5 | 0.125 | 13 |
| street-court-house | ground-floor | 1:100 | entrance | Entrance hall | yes | yes | none | 2.5 | 0.25 | 13 |
| street-court-house | ground-floor | 1:50 | stair | Stair | yes | yes | none | 2.5 | 0.125 | 5 |
| street-court-house | ground-floor | 1:100 | stair | Stair | yes | yes | none | 2.5 | 0.25 | 5 |
| street-court-house | first-floor | 1:50 | bedroom-1 | Bedroom 1 | yes | yes | none | 2.5 | 0.125 | 9 |
| street-court-house | first-floor | 1:100 | bedroom-1 | Bedroom 1 | yes | yes | none | 2.5 | 0.25 | 9 |
| street-court-house | first-floor | 1:50 | bedroom-2 | Bedroom 2 | yes | yes | none | 2.5 | 0.125 | 9 |
| street-court-house | first-floor | 1:100 | bedroom-2 | Bedroom 2 | yes | yes | none | 2.5 | 0.25 | 9 |
| street-court-house | first-floor | 1:50 | bath | Bath | yes | yes | none | 2.5 | 0.125 | 4 |
| street-court-house | first-floor | 1:100 | bath | Bath | yes | yes | none | 2.5 | 0.25 | 4 |
| street-court-house | first-floor | 1:50 | bedroom-3 | Bedroom 3 | yes | yes | none | 2.5 | 0.125 | 9 |
| street-court-house | first-floor | 1:100 | bedroom-3 | Bedroom 3 | yes | yes | none | 2.5 | 0.25 | 9 |
| street-court-house | first-floor | 1:50 | laundry | Laundry | yes | yes | none | 2.5 | 0.125 | 7 |
| street-court-house | first-floor | 1:100 | laundry | Laundry | yes | yes | none | 2.5 | 0.25 | 7 |
| street-court-house | first-floor | 1:50 | shower | Shower room | yes | yes | none | 2.5 | 0.125 | 11 |
| street-court-house | first-floor | 1:100 | shower | Shower room | yes | yes | none | 2.5 | 0.25 | 11 |
| street-court-house | first-floor | 1:50 | store | Store room | yes | yes | none | 2.5 | 0.125 | 10 |
| street-court-house | first-floor | 1:100 | store | Store room | yes | yes | none | 2.5 | 0.25 | 10 |
| street-court-house | first-floor | 1:50 | bedroom-4 | Bedroom 4 | yes | yes | none | 2.5 | 0.125 | 9 |
| street-court-house | first-floor | 1:100 | bedroom-4 | Bedroom 4 | yes | yes | none | 2.5 | 0.25 | 9 |
| street-court-house | first-floor | 1:50 | family | Family room | yes | yes | none | 2.5 | 0.125 | 11 |
| street-court-house | first-floor | 1:100 | family | Family room | yes | yes | none | 2.5 | 0.25 | 11 |
| street-court-house | first-floor | 1:50 | hall | Hall | yes | yes | none | 2.5 | 0.125 | 4 |
| street-court-house | first-floor | 1:100 | hall | Hall | yes | yes | none | 2.5 | 0.25 | 4 |
| street-court-house | first-floor | 1:50 | stair | Stair | yes | yes | none | 2.5 | 0.125 | 5 |
| street-court-house | first-floor | 1:100 | stair | Stair | yes | yes | none | 2.5 | 0.25 | 5 |
| street-court-house | second-floor | 1:50 | terrace | Roof terrace | yes | yes | none | 2.2 | 0.11 | 12 |
| street-court-house | second-floor | 1:100 | terrace | Roof terrace | yes | yes | none | 2.2 | 0.22 | 12 |
| street-court-house | second-floor | 1:50 | study | Study | yes | yes | none | 2.5 | 0.125 | 5 |
| street-court-house | second-floor | 1:100 | study | Study | yes | yes | none | 2.5 | 0.25 | 5 |
| street-court-house | second-floor | 1:50 | guest | Guest room | yes | yes | none | 2.5 | 0.125 | 10 |
| street-court-house | second-floor | 1:100 | guest | Guest room | yes | yes | none | 2.5 | 0.25 | 10 |
| street-court-house | second-floor | 1:50 | shower | Shower room | yes | yes | none | 2.5 | 0.125 | 11 |
| street-court-house | second-floor | 1:100 | shower | Shower room | yes | yes | none | 2.5 | 0.25 | 11 |
| street-court-house | second-floor | 1:50 | hall | Hall | yes | yes | none | 2.5 | 0.125 | 4 |
| street-court-house | second-floor | 1:100 | hall | Hall | yes | yes | none | 2.5 | 0.25 | 4 |
| street-court-house | second-floor | 1:50 | bath | Main bath | yes | yes | none | 2.5 | 0.125 | 9 |
| street-court-house | second-floor | 1:100 | bath | Main bath | yes | yes | none | 2.5 | 0.25 | 9 |
| street-court-house | second-floor | 1:50 | stair | Stair | yes | yes | none | 2.5 | 0.125 | 5 |
| street-court-house | second-floor | 1:100 | stair | Stair | yes | yes | none | 2.5 | 0.25 | 5 |
| street-court-house | second-floor | 1:50 | store | Store room | yes | yes | none | 2.5 | 0.125 | 10 |
| street-court-house | second-floor | 1:100 | store | Store room | yes | yes | none | 2.5 | 0.25 | 10 |
| street-court-house | second-floor | 1:50 | dressing | Dressing room | yes | yes | none | 2.5 | 0.125 | 13 |
| street-court-house | second-floor | 1:100 | dressing | Dressing room | yes | yes | none | 2.5 | 0.25 | 13 |
| street-court-house | second-floor | 1:50 | main-bedroom | Main bedroom | yes | yes | none | 2.5 | 0.125 | 12 |
| street-court-house | second-floor | 1:100 | main-bedroom | Main bedroom | yes | yes | none | 2.5 | 0.25 | 12 |
| street-court-house | second-floor | 1:50 | loggia | Loggia | yes | yes | none | 2.2 | 0.11 | 6 |
| street-court-house | second-floor | 1:100 | loggia | Loggia | yes | yes | none | 2.2 | 0.22 | 6 |
| twin-cantilever-house | ground-floor | 1:50 | hall | Entrance hall | yes | yes | none | 2.5 | 0.125 | 13 |
| twin-cantilever-house | ground-floor | 1:100 | hall | Entrance hall | yes | yes | none | 2.5 | 0.25 | 13 |
| twin-cantilever-house | ground-floor | 1:50 | shower-bath | Shower bath | yes | yes | none | 2.5 | 0.125 | 11 |
| twin-cantilever-house | ground-floor | 1:100 | shower-bath | Shower bath | yes | yes | gf-wc | 2.5 | 0.25 | 11 |
| twin-cantilever-house | ground-floor | 1:50 | pantry | Pantry | yes | yes | none | 2.5 | 0.125 | 6 |
| twin-cantilever-house | ground-floor | 1:100 | pantry | Pantry | yes | yes | none | 2.5 | 0.25 | 6 |
| twin-cantilever-house | ground-floor | 1:50 | cloakroom | Cloakroom | yes | yes | none | 2.5 | 0.125 | 9 |
| twin-cantilever-house | ground-floor | 1:100 | cloakroom | Cloakroom | yes | yes | none | 1.8 | 0.18 | 9 |
| twin-cantilever-house | ground-floor | 1:50 | dining | Dining | yes | yes | none | 2.5 | 0.125 | 6 |
| twin-cantilever-house | ground-floor | 1:100 | dining | Dining | yes | yes | none | 2.5 | 0.25 | 6 |
| twin-cantilever-house | ground-floor | 1:50 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.125 | 7 |
| twin-cantilever-house | ground-floor | 1:100 | kitchen | Kitchen | yes | yes | none | 2.5 | 0.25 | 7 |
| twin-cantilever-house | ground-floor | 1:50 | utility | Utility room | yes | yes | none | 2.5 | 0.125 | 12 |
| twin-cantilever-house | ground-floor | 1:100 | utility | Utility room | yes | yes | none | 2.5 | 0.25 | 12 |
| twin-cantilever-house | ground-floor | 1:50 | living | Living | yes | yes | none | 2.5 | 0.125 | 6 |
| twin-cantilever-house | ground-floor | 1:100 | living | Living | yes | yes | none | 2.5 | 0.25 | 6 |
| twin-cantilever-house | upper-floor | 1:50 | child-1 | Child 1 | yes | yes | none | 2.5 | 0.125 | 7 |
| twin-cantilever-house | upper-floor | 1:100 | child-1 | Child 1 | yes | yes | none | 2.5 | 0.25 | 7 |
| twin-cantilever-house | upper-floor | 1:50 | child-2 | Child 2 | yes | yes | none | 2.5 | 0.125 | 7 |
| twin-cantilever-house | upper-floor | 1:100 | child-2 | Child 2 | yes | yes | none | 2.5 | 0.25 | 7 |
| twin-cantilever-house | upper-floor | 1:50 | corridor | Hallway | yes | yes | none | 2.5 | 0.125 | 7 |
| twin-cantilever-house | upper-floor | 1:100 | corridor | Hallway | yes | yes | none | 2.5 | 0.25 | 7 |
| twin-cantilever-house | upper-floor | 1:50 | stair | Stair | yes | yes | none | 1.8 | 0.09 | 5 |
| twin-cantilever-house | upper-floor | 1:100 | stair | Stair | yes | yes | none | 1.8 | 0.18 | 5 |
| twin-cantilever-house | upper-floor | 1:50 | bathroom | Bathroom | yes | yes | none | 2.5 | 0.125 | 8 |
| twin-cantilever-house | upper-floor | 1:100 | bathroom | Bathroom | yes | yes | none | 2.5 | 0.25 | 8 |
| twin-cantilever-house | upper-floor | 1:50 | study | Study | yes | yes | none | 2.5 | 0.125 | 5 |
| twin-cantilever-house | upper-floor | 1:100 | study | Study | yes | yes | none | 2.5 | 0.25 | 5 |
| twin-cantilever-house | upper-floor | 1:50 | master-bath | Master bathroom | yes | yes | none | 2.5 | 0.125 | 15 |
| twin-cantilever-house | upper-floor | 1:100 | master-bath | Master bathroom | yes | yes | none | 2.5 | 0.25 | 15 |
| twin-cantilever-house | upper-floor | 1:50 | dressing | Dressing room | yes | yes | none | 2.5 | 0.125 | 13 |
| twin-cantilever-house | upper-floor | 1:100 | dressing | Dressing room | yes | yes | none | 2.5 | 0.25 | 13 |
| twin-cantilever-house | upper-floor | 1:50 | master-bedroom | Master bedroom | yes | yes | none | 2.5 | 0.125 | 14 |
| twin-cantilever-house | upper-floor | 1:100 | master-bedroom | Master bedroom | yes | yes | none | 2.5 | 0.25 | 14 |
| twin-cantilever-house | upper-floor | 1:50 | loggia | Loggia | yes | yes | none | 2.2 | 0.11 | 6 |
| twin-cantilever-house | upper-floor | 1:100 | loggia | Loggia | yes | yes | none | 2.2 | 0.22 | 6 |
| twin-cantilever-house | upper-floor | 1:50 | east-terrace | East roof terrace | yes | yes | none | 2.2 | 0.11 | 17 |
| twin-cantilever-house | upper-floor | 1:100 | east-terrace | East roof terrace | yes | yes | none | 2.2 | 0.22 | 17 |
| twin-cantilever-house | upper-floor | 1:50 | west-terrace | West roof terrace | yes | yes | none | 2.2 | 0.11 | 17 |
| twin-cantilever-house | upper-floor | 1:100 | west-terrace | West roof terrace | yes | yes | none | 2.2 | 0.22 | 17 |

## English and German titles

| house | storey | room | EN | DE | check |
|---|---|---|---|---|---|
| corner-football-house | ground-floor | kitchen | Kitchen | Kochen | ok |
| corner-football-house | ground-floor | dining | Dining | Essen | ok |
| corner-football-house | ground-floor | living | Living | Wohnen | ok |
| corner-football-house | ground-floor | hall | Entrance hall | Eingangshalle | ok |
| corner-football-house | ground-floor | corridor | Corridor | Flur | ok |
| corner-football-house | ground-floor | cloakroom | Cloakroom | Garderobe | ok |
| corner-football-house | ground-floor | wc | WC | WC | equal-allowed |
| corner-football-house | ground-floor | office | Office | Büro | ok |
| corner-football-house | ground-floor | technical | Plant room | Technikraum | ok |
| corner-football-house | ground-floor | guest | Guest room | Gästezimmer | ok |
| corner-football-house | ground-floor | shower | Shower room | Duschbad | ok |
| corner-football-house | ground-floor | pantry | Pantry | Vorratsraum | ok |
| corner-football-house | upper-floor | loggia-east | Loggia | Loggia | equal-allowed |
| corner-football-house | upper-floor | child-1 | Child's room 1 | Kinderzimmer 1 | ok |
| corner-football-house | upper-floor | child-2 | Child's room 2 | Kinderzimmer 2 | ok |
| corner-football-house | upper-floor | child-3 | Child's room 3 | Kinderzimmer 3 | ok |
| corner-football-house | upper-floor | corridor-upper | Corridor | Flur | ok |
| corner-football-house | upper-floor | linen | Linen | Wäsche | ok |
| corner-football-house | upper-floor | bath | Bathroom | Bad | ok |
| corner-football-house | upper-floor | laundry | Laundry | Waschküche | ok |
| corner-football-house | upper-floor | wc-upper | WC | WC | equal-allowed |
| corner-football-house | upper-floor | lobby-upper | Lobby | Vorraum | ok |
| corner-football-house | upper-floor | play | Playroom | Spielzimmer | ok |
| corner-football-house | upper-floor | gallery | Gallery | Galerie | ok |
| corner-football-house | upper-floor | terrace | Terrace | Terrasse | ok |
| corner-football-house | upper-floor | master | Master bedroom | Elternzimmer | ok |
| corner-football-house | upper-floor | dressing | Dressing room | Ankleide | ok |
| corner-football-house | upper-floor | master-bath | Master bath | Elternbad | ok |
| corner-football-house | upper-floor | loggia-master | Loggia | Loggia | equal-allowed |
| courtyard-pool-house | cellar | cellar-corridor | Cellar corridor | Kellerflur | ok |
| courtyard-pool-house | cellar | storage | Storage | Abstellraum | ok |
| courtyard-pool-house | cellar | hobby | Hobby room | Hobbyraum | ok |
| courtyard-pool-house | cellar | cellar | Cellar | Keller | ok |
| courtyard-pool-house | cellar | technical | Technical room | Technikraum | ok |
| courtyard-pool-house | ground-floor | hall | Entrance hall | Eingangshalle | ok |
| courtyard-pool-house | ground-floor | wc | WC | WC | equal-allowed |
| courtyard-pool-house | ground-floor | pantry | Pantry | Vorratsraum | ok |
| courtyard-pool-house | ground-floor | kitchen | Kitchen | Kochen | ok |
| courtyard-pool-house | ground-floor | dining | Dining | Essen | ok |
| courtyard-pool-house | ground-floor | living | Living | Wohnen | ok |
| courtyard-pool-house | ground-floor | loggia | Loggia | Loggia | equal-allowed |
| courtyard-pool-house | ground-floor | corridor | Corridor | Flur | ok |
| courtyard-pool-house | ground-floor | child-1 | Child's room 1 | Kinderzimmer 1 | ok |
| courtyard-pool-house | ground-floor | child-2 | Child's room 2 | Kinderzimmer 2 | ok |
| courtyard-pool-house | ground-floor | bath | Bath | Bad | ok |
| courtyard-pool-house | ground-floor | master-bath | Master bath | Elternbad | ok |
| courtyard-pool-house | ground-floor | master | Master bedroom | Elternzimmer | ok |
| courtyard-pool-house | ground-floor | study | Study | Arbeitszimmer | ok |
| courtyard-pool-house | ground-floor | laundry | Laundry | Waschküche | ok |
| garden-veranda-house | ground-floor | hall | Entrance hall | Eingangshalle | ok |
| garden-veranda-house | ground-floor | study | Study | Arbeitszimmer | ok |
| garden-veranda-house | ground-floor | technical | Technical room | Technikraum | ok |
| garden-veranda-house | ground-floor | wc | WC | WC | equal-allowed |
| garden-veranda-house | ground-floor | corridor | Corridor | Flur | ok |
| garden-veranda-house | ground-floor | kitchen | Kitchen | Kochen | ok |
| garden-veranda-house | ground-floor | dining | Dining | Essen | ok |
| garden-veranda-house | ground-floor | living | Living | Wohnen | ok |
| garden-veranda-house | ground-floor | loggia | Loggia | Loggia | equal-allowed |
| garden-veranda-house | ground-floor | child-1 | Child's room 1 | Kinderzimmer 1 | ok |
| garden-veranda-house | ground-floor | child-2 | Child's room 2 | Kinderzimmer 2 | ok |
| garden-veranda-house | ground-floor | bath | Bathroom | Bad | ok |
| garden-veranda-house | ground-floor | master | Master bedroom | Elternzimmer | ok |
| garden-veranda-house | ground-floor | master-bath | Master bath | Elternbad | ok |
| garden-veranda-house | ground-floor | veranda | Veranda | Veranda | equal-NOT-allowed |
| hillside-badminton-house | cellar | entrance | Entrance hall | Eingangshalle | ok |
| hillside-badminton-house | cellar | wc | WC | WC | equal-allowed |
| hillside-badminton-house | cellar | lift | Lift | Aufzug | ok |
| hillside-badminton-house | cellar | garage | Garage | Garage | equal-allowed |
| hillside-badminton-house | cellar | technical | Technical room | Technikraum | ok |
| hillside-badminton-house | ground-floor | child-room | Child's room | Kinderzimmer | ok |
| hillside-badminton-house | ground-floor | guest-room | Guest room | Gästezimmer | ok |
| hillside-badminton-house | ground-floor | hall | Corridor | Flur | ok |
| hillside-badminton-house | ground-floor | bath | Shower room | Duschbad | ok |
| hillside-badminton-house | ground-floor | lift | Lift | Aufzug | ok |
| hillside-badminton-house | ground-floor | storage | Storage | Abstellraum | ok |
| hillside-badminton-house | ground-floor | loggia | Loggia | Loggia | equal-allowed |
| hillside-badminton-house | upper-floor | master-bedroom | Parents' room | Elternzimmer | ok |
| hillside-badminton-house | upper-floor | child-room | Child's room | Kinderzimmer | ok |
| hillside-badminton-house | upper-floor | hall | Corridor | Flur | ok |
| hillside-badminton-house | upper-floor | bath | Bathroom | Bad | ok |
| hillside-badminton-house | upper-floor | master-bath | Parents' bathroom | Elternbad | ok |
| hillside-badminton-house | upper-floor | lift | Lift | Aufzug | ok |
| hillside-badminton-house | upper-floor | laundry | Laundry | Waschküche | ok |
| hillside-badminton-house | upper-floor | loggia | Loggia | Loggia | equal-allowed |
| hillside-badminton-house | top-floor | living | Living | Wohnen | ok |
| hillside-badminton-house | top-floor | kitchen | Cooking | Kochen | ok |
| hillside-badminton-house | top-floor | dining | Dining | Essen | ok |
| hillside-badminton-house | top-floor | hall | Corridor | Flur | ok |
| hillside-badminton-house | top-floor | pantry | Pantry | Vorratsraum | ok |
| hillside-badminton-house | top-floor | wc | WC | WC | equal-allowed |
| hillside-badminton-house | top-floor | lift | Lift | Aufzug | ok |
| hillside-badminton-house | top-floor | storage | Storage | Abstellraum | ok |
| hillside-badminton-house | top-floor | loggia | Loggia | Loggia | equal-allowed |
| hillside-badminton-house | top-floor | veranda | Veranda | Veranda | equal-NOT-allowed |
| slope-cantilever-house | cellar | storage | Storeroom | Keller | ok |
| slope-cantilever-house | cellar | technical | Technical room | Technikraum | ok |
| slope-cantilever-house | ground-floor | entrance | Entrance hall | Eingangshalle | ok |
| slope-cantilever-house | ground-floor | corridor | Corridor | Flur | ok |
| slope-cantilever-house | ground-floor | wc | WC | WC | equal-allowed |
| slope-cantilever-house | ground-floor | laundry | Laundry | Waschküche | ok |
| slope-cantilever-house | ground-floor | pantry | Pantry | Vorrat | ok |
| slope-cantilever-house | ground-floor | kitchen | Kitchen | Kochen | ok |
| slope-cantilever-house | ground-floor | dining | Dining | Essen | ok |
| slope-cantilever-house | ground-floor | living | Living | Wohnen | ok |
| slope-cantilever-house | upper-floor | bath | Bath | Bad | ok |
| slope-cantilever-house | upper-floor | child-1 | Child's room 1 | Kinderzimmer 1 | ok |
| slope-cantilever-house | upper-floor | child-2 | Child's room 2 | Kinderzimmer 2 | ok |
| slope-cantilever-house | upper-floor | corridor | Corridor | Flur | ok |
| slope-cantilever-house | upper-floor | dressing | Dressing room | Ankleide | ok |
| slope-cantilever-house | upper-floor | master-bath | Master bath | Elternbad | ok |
| slope-cantilever-house | upper-floor | master | Master bedroom | Elternzimmer | ok |
| slope-cantilever-house | upper-floor | loggia | Loggia | Loggia | equal-allowed |
| stacked-box-house | cellar | hobby | Hobby room | Hobbyraum | ok |
| stacked-box-house | cellar | storage | Storage | Abstellraum | ok |
| stacked-box-house | cellar | cellar-hall | Cellar hall | Kellerflur | ok |
| stacked-box-house | cellar | cellar-wc | WC | WC | equal-allowed |
| stacked-box-house | cellar | laundry | Laundry | Waschküche | ok |
| stacked-box-house | cellar | technical | Technical room | Technikraum | ok |
| stacked-box-house | ground-floor | hall | Entrance hall | Eingangshalle | ok |
| stacked-box-house | ground-floor | wc | WC | WC | equal-allowed |
| stacked-box-house | ground-floor | kitchen | Kitchen | Kochen | ok |
| stacked-box-house | ground-floor | dining | Dining | Essen | ok |
| stacked-box-house | ground-floor | living | Living | Wohnen | ok |
| stacked-box-house | middle-floor | child-1 | Child's room 1 | Kinderzimmer 1 | ok |
| stacked-box-house | middle-floor | middle-hall | Corridor | Flur | ok |
| stacked-box-house | middle-floor | bath | Bathroom | Bad | ok |
| stacked-box-house | middle-floor | shower | Shower room | Duschbad | ok |
| stacked-box-house | middle-floor | child-2 | Child's room 2 | Kinderzimmer 2 | ok |
| stacked-box-house | middle-floor | loggia | Loggia | Loggia | equal-allowed |
| stacked-box-house | top-floor | master | Master bedroom | Elternzimmer | ok |
| stacked-box-house | top-floor | top-hall | Corridor | Flur | ok |
| stacked-box-house | top-floor | top-bath | Bathroom | Bad | ok |
| stacked-box-house | top-floor | guest | Guest room | Gästezimmer | ok |
| street-court-house | ground-floor | living | Living room | Wohnzimmer | ok |
| street-court-house | ground-floor | dining | Dining | Essen | ok |
| street-court-house | ground-floor | kitchen | Kitchen | Küche | ok |
| street-court-house | ground-floor | pantry | Pantry | Vorratsraum | ok |
| street-court-house | ground-floor | garage | Garage | Garage | equal-allowed |
| street-court-house | ground-floor | hall | Hall | Flur | ok |
| street-court-house | ground-floor | technical | Plant room | Technikraum | ok |
| street-court-house | ground-floor | wc | WC | WC | equal-allowed |
| street-court-house | ground-floor | entrance | Entrance hall | Eingangshalle | ok |
| street-court-house | ground-floor | stair | Stair | Treppe | ok |
| street-court-house | first-floor | bedroom-1 | Bedroom 1 | Kinderzimmer 1 | ok |
| street-court-house | first-floor | bedroom-2 | Bedroom 2 | Kinderzimmer 2 | ok |
| street-court-house | first-floor | bath | Bath | Bad | ok |
| street-court-house | first-floor | bedroom-3 | Bedroom 3 | Kinderzimmer 3 | ok |
| street-court-house | first-floor | laundry | Laundry | Waschküche | ok |
| street-court-house | first-floor | shower | Shower room | Duschbad | ok |
| street-court-house | first-floor | store | Store room | Abstellraum | ok |
| street-court-house | first-floor | bedroom-4 | Bedroom 4 | Kinderzimmer 4 | ok |
| street-court-house | first-floor | family | Family room | Familienzimmer | ok |
| street-court-house | first-floor | hall | Hall | Flur | ok |
| street-court-house | first-floor | stair | Stair | Treppe | ok |
| street-court-house | second-floor | terrace | Roof terrace | Dachterrasse | ok |
| street-court-house | second-floor | study | Study | Arbeitszimmer | ok |
| street-court-house | second-floor | guest | Guest room | Gästezimmer | ok |
| street-court-house | second-floor | shower | Shower room | Duschbad | ok |
| street-court-house | second-floor | hall | Hall | Flur | ok |
| street-court-house | second-floor | bath | Main bath | Elternbad | ok |
| street-court-house | second-floor | stair | Stair | Treppe | ok |
| street-court-house | second-floor | store | Store room | Abstellraum | ok |
| street-court-house | second-floor | dressing | Dressing room | Ankleide | ok |
| street-court-house | second-floor | main-bedroom | Main bedroom | Elternzimmer | ok |
| street-court-house | second-floor | loggia | Loggia | Loggia | equal-allowed |
| twin-cantilever-house | ground-floor | hall | Entrance hall | Eingangshalle | ok |
| twin-cantilever-house | ground-floor | shower-bath | Shower bath | Duschbad | ok |
| twin-cantilever-house | ground-floor | pantry | Pantry | Vorrat | ok |
| twin-cantilever-house | ground-floor | cloakroom | Cloakroom | Garderobe | ok |
| twin-cantilever-house | ground-floor | dining | Dining | Essen | ok |
| twin-cantilever-house | ground-floor | kitchen | Kitchen | Küche | ok |
| twin-cantilever-house | ground-floor | utility | Utility room | Hauswirtschaft | ok |
| twin-cantilever-house | ground-floor | living | Living | Wohnen | ok |
| twin-cantilever-house | upper-floor | child-1 | Child 1 | Kind 1 | ok |
| twin-cantilever-house | upper-floor | child-2 | Child 2 | Kind 2 | ok |
| twin-cantilever-house | upper-floor | corridor | Hallway | Flur | ok |
| twin-cantilever-house | upper-floor | stair | Stair | Treppe | ok |
| twin-cantilever-house | upper-floor | bathroom | Bathroom | Bad | ok |
| twin-cantilever-house | upper-floor | study | Study | Arbeitszimmer | ok |
| twin-cantilever-house | upper-floor | master-bath | Master bathroom | Elternbad | ok |
| twin-cantilever-house | upper-floor | dressing | Dressing room | Ankleide | ok |
| twin-cantilever-house | upper-floor | master-bedroom | Master bedroom | Elternzimmer | ok |
| twin-cantilever-house | upper-floor | loggia | Loggia | Loggia | equal-allowed |
| twin-cantilever-house | upper-floor | east-terrace | East roof terrace | Dachterrasse Ost | ok |
| twin-cantilever-house | upper-floor | west-terrace | West roof terrace | Dachterrasse West | ok |
